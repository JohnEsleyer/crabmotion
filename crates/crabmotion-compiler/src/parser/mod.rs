use crate::ast::*;
use crate::diagnostics::{Diagnostic, SourceSpan};
use crate::lexer::token::{Token, TokenKind};
use crate::lexer::Lexer;

pub struct Parser {
    tokens: Vec<Token>,
    cursor: usize,
}

impl Parser {
    pub fn new(source: &str) -> Self {
        let mut lexer = Lexer::new(source);
        let tokens = lexer.tokenize().unwrap_or_else(|_| vec![Token::new(TokenKind::Eof, SourceSpan::zero())]);
        Self { tokens, cursor: 0 }
    }

    fn peek(&self) -> &TokenKind {
        &self.tokens.get(self.cursor).map(|t| &t.kind).unwrap_or(&TokenKind::Eof)
    }

    fn current_span(&self) -> SourceSpan {
        self.tokens.get(self.cursor).map(|t| t.span).unwrap_or(SourceSpan::zero())
    }

    fn advance(&mut self) -> Token {
        if self.cursor < self.tokens.len() {
            let tok = self.tokens[self.cursor].clone();
            self.cursor += 1;
            tok
        } else {
            Token::new(TokenKind::Eof, SourceSpan::zero())
        }
    }

    fn expect(&mut self, expected: TokenKind) -> Result<Token, Diagnostic> {
        let current = self.peek();
        if std::mem::discriminant(current) == std::mem::discriminant(&expected) {
            Ok(self.advance())
        } else {
            Err(Diagnostic::error(
                format!("Expected {expected:?}, found {current:?}"),
                self.current_span(),
            ))
        }
    }

    pub fn parse_project_file(&mut self) -> Result<ProjectFile, Diagnostic> {
        let mut config = None;
        let mut components = Vec::new();
        let mut items = Vec::new();

        while *self.peek() != TokenKind::Eof {
            match self.peek() {
                TokenKind::Project => {
                    config = Some(self.parse_project_config()?);
                }
                TokenKind::Component => {
                    components.push(self.parse_component()?);
                }
                TokenKind::Box => {
                    items.push(TimelineItem::Box(self.parse_box_node()?));
                }
                TokenKind::Clip => {
                    items.push(TimelineItem::Clip(self.parse_clip_node()?));
                }
                TokenKind::Audio => {
                    items.push(TimelineItem::Audio(self.parse_audio_node()?));
                }
                TokenKind::Transition => {
                    items.push(TimelineItem::Transition(self.parse_transition_node()?));
                }
                _ => {
                    return Err(Diagnostic::error(format!("Unexpected token: {:?}", self.peek()), self.current_span()));
                }
            }
        }

        Ok(ProjectFile { config, components, items })
    }

    fn parse_project_config(&mut self) -> Result<ProjectConfig, Diagnostic> {
        let start_span = self.expect(TokenKind::Project)?.span;
        self.expect(TokenKind::OpenBrace)?;

        let mut width = 1920;
        let mut height = 1080;
        let mut fps = 60.0;
        let mut background = "#000000".to_string();

        while *self.peek() != TokenKind::CloseBrace && *self.peek() != TokenKind::Eof {
            match self.peek() {
                TokenKind::Ident(id) if id == "resolution" => {
                    self.advance();
                    self.expect(TokenKind::Colon)?;
                    if let TokenKind::Resolution(w, h) = self.advance().kind {
                        width = w;
                        height = h;
                    }
                }
                TokenKind::Ident(id) if id == "fps" => {
                    self.advance();
                    self.expect(TokenKind::Colon)?;
                    match self.advance().kind {
                        TokenKind::Number(n) | TokenKind::Fps(n) => fps = n,
                        other => return Err(Diagnostic::error(format!("Expected fps number, found {other:?}"), self.current_span())),
                    }
                }
                TokenKind::Ident(id) if id == "background" => {
                    self.advance();
                    self.expect(TokenKind::Colon)?;
                    match self.advance().kind {
                        TokenKind::HexColor(hex) => background = hex,
                        TokenKind::StringLit(s) => background = s,
                        other => return Err(Diagnostic::error(format!("Expected color, found {other:?}"), self.current_span())),
                    }
                }
                _ => {
                    self.advance();
                }
            }
        }

        let end_span = self.expect(TokenKind::CloseBrace)?.span;
        Ok(ProjectConfig {
            width,
            height,
            fps,
            background,
            span: SourceSpan::new(start_span.start, end_span.end, start_span.line, start_span.column),
        })
    }

    fn parse_component(&mut self) -> Result<ComponentDef, Diagnostic> {
        let start_span = self.expect(TokenKind::Component)?.span;
        let name = match self.advance().kind {
            TokenKind::Ident(id) => id,
            other => return Err(Diagnostic::error(format!("Expected component identifier, found {other:?}"), self.current_span())),
        };

        self.expect(TokenKind::OpenParen)?;
        let mut params = Vec::new();
        while *self.peek() != TokenKind::CloseParen && *self.peek() != TokenKind::Eof {
            if let TokenKind::Ident(param) = self.advance().kind {
                params.push(param);
            }
            if *self.peek() == TokenKind::Comma {
                self.advance();
            }
        }
        self.expect(TokenKind::CloseParen)?;
        let body = self.parse_box_node()?;

        Ok(ComponentDef {
            name,
            params,
            body,
            span: start_span,
        })
    }

    pub fn parse_box_node(&mut self) -> Result<BoxNode, Diagnostic> {
        let start_span = self.expect(TokenKind::Box)?.span;
        self.expect(TokenKind::OpenBrace)?;

        let mut node = BoxNode {
            duration: None,
            width: None,
            height: None,
            direction: None,
            align_items: None,
            justify_content: None,
            gap: None,
            padding: None,
            background: None,
            radius: None,
            opacity: None,
            children: Vec::new(),
            overlays: Vec::new(),
            span: start_span,
        };

        while *self.peek() != TokenKind::CloseBrace && *self.peek() != TokenKind::Eof {
            match self.peek() {
                TokenKind::Box => {
                    node.children.push(NodeChild::Box(self.parse_box_node()?));
                }
                TokenKind::Text => {
                    node.children.push(NodeChild::Text(self.parse_text_node()?));
                }
                TokenKind::Overlay => {
                    node.overlays.push(self.parse_overlay_node()?);
                }
                TokenKind::Ident(id) => {
                    let prop = id.clone();
                    self.advance();
                    self.expect(TokenKind::Colon)?;

                    match prop.as_str() {
                        "duration" => {
                            if let TokenKind::Seconds(s) = self.advance().kind {
                                node.duration = Some(s);
                            }
                        }
                        "width" => node.width = Some(self.parse_dim()?),
                        "height" => node.height = Some(self.parse_dim()?),
                        "direction" => {
                            if let TokenKind::Ident(dir) = self.advance().kind {
                                node.direction = Some(dir);
                            }
                        }
                        "align_items" => {
                            if let TokenKind::Ident(v) = self.advance().kind {
                                node.align_items = Some(v);
                            }
                        }
                        "justify_content" => {
                            if let TokenKind::Ident(v) = self.advance().kind {
                                node.justify_content = Some(v);
                            }
                        }
                        "gap" => {
                            if let TokenKind::Pixels(px) = self.advance().kind {
                                node.gap = Some(px);
                            }
                        }
                        "padding" => {
                            if let TokenKind::Pixels(px) = self.advance().kind {
                                node.padding = Some(px);
                            }
                        }
                        "background" => {
                            match self.advance().kind {
                                TokenKind::HexColor(h) => node.background = Some(h),
                                TokenKind::StringLit(s) => node.background = Some(s),
                                _ => {}
                            }
                        }
                        "radius" => {
                            if let TokenKind::Pixels(px) = self.advance().kind {
                                node.radius = Some(px);
                            }
                        }
                        "opacity" => {
                            node.opacity = Some(self.parse_expr()?);
                        }
                        _ => {
                            self.advance();
                        }
                    }
                }
                _ => {
                    self.advance();
                }
            }
        }

        self.expect(TokenKind::CloseBrace)?;
        Ok(node)
    }

    fn parse_dim(&mut self) -> Result<DimVal, Diagnostic> {
        match self.advance().kind {
            TokenKind::Pixels(px) => Ok(DimVal::Px(px)),
            TokenKind::Percentage(p) => Ok(DimVal::Percent(p)),
            TokenKind::Ident(id) if id == "auto" => Ok(DimVal::Auto),
            other => Err(Diagnostic::error(format!("Expected dimension, found {other:?}"), self.current_span())),
        }
    }

    fn parse_text_node(&mut self) -> Result<TextNode, Diagnostic> {
        let start_span = self.expect(TokenKind::Text)?.span;
        self.expect(TokenKind::OpenParen)?;
        let content = match self.advance().kind {
            TokenKind::StringLit(s) => s,
            TokenKind::Ident(id) => id,
            other => return Err(Diagnostic::error(format!("Expected text content, found {other:?}"), self.current_span())),
        };
        self.expect(TokenKind::CloseParen)?;
        self.expect(TokenKind::OpenBrace)?;

        let mut font_family = "Inter".to_string();
        let mut font_size = 24.0;
        let mut font_weight = "regular".to_string();
        let mut color = "#ffffff".to_string();

        while *self.peek() != TokenKind::CloseBrace && *self.peek() != TokenKind::Eof {
            if let TokenKind::Ident(id) = self.advance().kind {
                self.expect(TokenKind::Colon)?;
                match id.as_str() {
                    "color" => {
                        if let TokenKind::HexColor(h) = self.advance().kind {
                            color = h;
                        }
                    }
                    "font_size" => {
                        if let TokenKind::Pixels(px) = self.advance().kind {
                            font_size = px;
                        }
                    }
                    "font_family" => {
                        if let TokenKind::StringLit(s) = self.advance().kind {
                            font_family = s;
                        }
                    }
                    "font_weight" => {
                        if let TokenKind::Ident(w) = self.advance().kind {
                            font_weight = w;
                        }
                    }
                    _ => { self.advance(); }
                }
            }
        }

        self.expect(TokenKind::CloseBrace)?;
        Ok(TextNode {
            content,
            font_family,
            font_size,
            font_weight,
            color,
            span: start_span,
        })
    }

    fn parse_clip_node(&mut self) -> Result<ClipNode, Diagnostic> {
        let start_span = self.expect(TokenKind::Clip)?.span;
        let src = match self.advance().kind {
            TokenKind::StringLit(s) => s,
            other => return Err(Diagnostic::error(format!("Expected clip source path, found {other:?}"), self.current_span())),
        };
        self.expect(TokenKind::OpenBrace)?;

        let mut duration = None;
        let mut trim_start = None;
        let mut trim_end = None;
        let mut overlays = Vec::new();

        while *self.peek() != TokenKind::CloseBrace && *self.peek() != TokenKind::Eof {
            match self.peek() {
                TokenKind::Overlay => overlays.push(self.parse_overlay_node()?),
                TokenKind::Ident(id) if id == "duration" => {
                    self.advance();
                    self.expect(TokenKind::Colon)?;
                    if let TokenKind::Seconds(s) = self.advance().kind {
                        duration = Some(s);
                    }
                }
                TokenKind::Ident(id) if id == "trim" => {
                    self.advance();
                    self.expect(TokenKind::Colon)?;
                    if let TokenKind::Seconds(start) = self.advance().kind {
                        trim_start = Some(start);
                    }
                    self.expect(TokenKind::DotDot)?;
                    if let TokenKind::Seconds(end) = self.advance().kind {
                        trim_end = Some(end);
                    }
                }
                _ => { self.advance(); }
            }
        }

        self.expect(TokenKind::CloseBrace)?;
        Ok(ClipNode {
            src,
            duration,
            trim_start,
            trim_end,
            overlays,
            span: start_span,
        })
    }

    fn parse_audio_node(&mut self) -> Result<AudioNode, Diagnostic> {
        let start_span = self.expect(TokenKind::Audio)?.span;
        let src = match self.advance().kind {
            TokenKind::StringLit(s) => s,
            other => return Err(Diagnostic::error(format!("Expected audio source path, found {other:?}"), self.current_span())),
        };
        self.expect(TokenKind::OpenBrace)?;

        let mut start = 0.0;
        let mut volume = 1.0;
        let mut fade_in = None;
        let mut fade_out = None;

        while *self.peek() != TokenKind::CloseBrace && *self.peek() != TokenKind::Eof {
            if let TokenKind::Ident(id) = self.advance().kind {
                self.expect(TokenKind::Colon)?;
                match id.as_str() {
                    "start" => {
                        if let TokenKind::Seconds(s) = self.advance().kind {
                            start = s;
                        }
                    }
                    "volume" => {
                        if let TokenKind::Number(v) = self.advance().kind {
                            volume = v as f32;
                        }
                    }
                    "fade_in" => {
                        if let TokenKind::Seconds(s) = self.advance().kind {
                            fade_in = Some(s);
                        }
                    }
                    "fade_out" => {
                        if let TokenKind::Seconds(s) = self.advance().kind {
                            fade_out = Some(s);
                        }
                    }
                    _ => { self.advance(); }
                }
            }
        }

        self.expect(TokenKind::CloseBrace)?;
        Ok(AudioNode {
            src,
            start,
            volume,
            fade_in,
            fade_out,
            span: start_span,
        })
    }

    fn parse_overlay_node(&mut self) -> Result<OverlayNode, Diagnostic> {
        let start_span = self.expect(TokenKind::Overlay)?.span;
        self.expect(TokenKind::At)?;
        let at = match self.advance().kind {
            TokenKind::Seconds(s) => s,
            other => return Err(Diagnostic::error(format!("Expected overlay start time, found {other:?}"), self.current_span())),
        };
        self.expect(TokenKind::For)?;
        let duration = match self.advance().kind {
            TokenKind::Seconds(s) => s,
            other => return Err(Diagnostic::error(format!("Expected overlay duration, found {other:?}"), self.current_span())),
        };

        let content = self.parse_box_node()?;
        Ok(OverlayNode {
            at,
            duration,
            content,
            span: start_span,
        })
    }

    fn parse_transition_node(&mut self) -> Result<TransitionNode, Diagnostic> {
        let start_span = self.expect(TokenKind::Transition)?.span;
        let name = match self.advance().kind {
            TokenKind::Ident(id) => id,
            other => return Err(Diagnostic::error(format!("Expected transition name, found {other:?}"), self.current_span())),
        };

        self.expect(TokenKind::OpenParen)?;
        let mut duration = 0.5;
        while *self.peek() != TokenKind::CloseParen && *self.peek() != TokenKind::Eof {
            if let TokenKind::Ident(id) = self.advance().kind {
                if id == "duration" {
                    self.expect(TokenKind::Colon)?;
                    if let TokenKind::Seconds(s) = self.advance().kind {
                        duration = s;
                    }
                }
            }
        }
        self.expect(TokenKind::CloseParen)?;

        Ok(TransitionNode {
            name,
            duration,
            span: start_span,
        })
    }

    fn parse_expr(&mut self) -> Result<Expr, Diagnostic> {
        match self.peek() {
            TokenKind::Number(n) => {
                let val = *n;
                self.advance();
                Ok(Expr::Num(val))
            }
            TokenKind::Spring => {
                self.advance();
                self.expect(TokenKind::OpenParen)?;
                let mut from = 0.0;
                let mut to = 1.0;
                let mut stiffness = 170.0;
                let mut damping = 26.0;

                while *self.peek() != TokenKind::CloseParen && *self.peek() != TokenKind::Eof {
                    if let TokenKind::Ident(id) = self.advance().kind {
                        self.expect(TokenKind::Colon)?;
                        if let TokenKind::Number(val) = self.advance().kind {
                            match id.as_str() {
                                "from" => from = val,
                                "to" => to = val,
                                "stiffness" => stiffness = val,
                                "damping" => damping = val,
                                _ => {}
                            }
                        }
                    }
                    if *self.peek() == TokenKind::Comma {
                        self.advance();
                    }
                }
                self.expect(TokenKind::CloseParen)?;
                Ok(Expr::Spring { from, to, stiffness, damping })
            }
            TokenKind::Animate => {
                self.advance();
                self.expect(TokenKind::OpenParen)?;
                let mut keyframes = Vec::new();

                while *self.peek() != TokenKind::CloseParen && *self.peek() != TokenKind::Eof {
                    let from_val = match self.advance().kind {
                        TokenKind::Number(n) => n,
                        other => return Err(Diagnostic::error(format!("Expected keyframe start value, found {other:?}"), self.current_span())),
                    };
                    self.expect(TokenKind::Arrow)?;
                    let to_val = match self.advance().kind {
                        TokenKind::Number(n) => n,
                        other => return Err(Diagnostic::error(format!("Expected keyframe target value, found {other:?}"), self.current_span())),
                    };
                    self.expect(TokenKind::At)?;
                    let at_time = match self.advance().kind {
                        TokenKind::Seconds(s) => s,
                        other => return Err(Diagnostic::error(format!("Expected keyframe at timestamp, found {other:?}"), self.current_span())),
                    };

                    keyframes.push(Keyframe { from_val, to_val, at_time, duration: None });
                    if *self.peek() == TokenKind::Comma {
                        self.advance();
                    }
                }
                self.expect(TokenKind::CloseParen)?;
                Ok(Expr::Animate(keyframes))
            }
            other => Err(Diagnostic::error(format!("Expected expression, found {other:?}"), self.current_span())),
        }
    }
}
