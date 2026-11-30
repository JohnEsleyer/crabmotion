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
        let tokens = lexer
            .tokenize()
            .unwrap_or_else(|_| vec![Token::new(TokenKind::Eof, SourceSpan::zero())]);
        Self { tokens, cursor: 0 }
    }

    fn peek(&self) -> &TokenKind {
        self.tokens
            .get(self.cursor)
            .map(|t| &t.kind)
            .unwrap_or(&TokenKind::Eof)
    }

    fn current_span(&self) -> SourceSpan {
        self.tokens
            .get(self.cursor)
            .map(|t| t.span)
            .unwrap_or(SourceSpan::zero())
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
                TokenKind::Overlay => {
                    items.push(TimelineItem::Overlay(self.parse_overlay_node()?));
                }
                TokenKind::Transition => {
                    items.push(TimelineItem::Transition(self.parse_transition_node()?));
                }
                _ => {
                    return Err(Diagnostic::error(
                        format!("Unexpected token: {:?}", self.peek()),
                        self.current_span(),
                    ));
                }
            }
        }

        Ok(ProjectFile {
            config,
            components,
            items,
        })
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
                        other => {
                            return Err(Diagnostic::error(
                                format!("Expected fps number, found {other:?}"),
                                self.current_span(),
                            ))
                        }
                    }
                }
                TokenKind::Ident(id) if id == "background" => {
                    self.advance();
                    self.expect(TokenKind::Colon)?;
                    match self.advance().kind {
                        TokenKind::HexColor(hex) => background = hex,
                        TokenKind::StringLit(s) => background = s,
                        other => {
                            return Err(Diagnostic::error(
                                format!("Expected color, found {other:?}"),
                                self.current_span(),
                            ))
                        }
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
            other => {
                return Err(Diagnostic::error(
                    format!("Expected component identifier, found {other:?}"),
                    self.current_span(),
                ))
            }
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

    fn empty_box_node(span: SourceSpan) -> BoxNode {
        BoxNode {
            duration: None,
            width: None,
            height: None,
            x: None,
            y: None,
            anchor: None,
            direction: None,
            align_items: None,
            justify_content: None,
            gap: None,
            padding: None,
            background: None,
            radius: None,
            opacity: None,
            blend: None,
            z_index: 0,
            children: Vec::new(),
            overlays: Vec::new(),
            audio: Vec::new(),
            span,
        }
    }

    pub fn parse_box_node(&mut self) -> Result<BoxNode, Diagnostic> {
        let start_span = self.expect(TokenKind::Box)?.span;
        self.expect(TokenKind::OpenBrace)?;
        let node = self.parse_box_body(start_span)?;
        self.expect(TokenKind::CloseBrace)?;
        Ok(node)
    }

    fn parse_box_body(&mut self, start_span: SourceSpan) -> Result<BoxNode, Diagnostic> {
        let mut node = Self::empty_box_node(start_span);

        while *self.peek() != TokenKind::CloseBrace && *self.peek() != TokenKind::Eof {
            match self.peek() {
                TokenKind::Box => {
                    node.children.push(NodeChild::Box(self.parse_box_node()?));
                }
                TokenKind::Text => {
                    node.children.push(NodeChild::Text(self.parse_text_node()?));
                }
                TokenKind::Clip => {
                    node.children.push(NodeChild::Clip(self.parse_clip_node()?));
                }
                TokenKind::Overlay => {
                    node.overlays.push(self.parse_overlay_node()?);
                }
                TokenKind::Audio => {
                    node.audio.push(self.parse_audio_node()?);
                }
                TokenKind::Ident(id) => {
                    let prop = id.clone();
                    self.advance();
                    self.expect(TokenKind::Colon)?;
                    self.apply_box_property(&mut node, &prop)?;
                }
                _ => {
                    self.advance();
                }
            }
        }

        Ok(node)
    }

    fn apply_box_property(&mut self, node: &mut BoxNode, prop: &str) -> Result<(), Diagnostic> {
        match prop {
            "duration" => node.duration = Some(self.parse_time_seconds()?),
            "width" => node.width = Some(self.parse_dim()?),
            "height" => node.height = Some(self.parse_dim()?),
            "x" | "left" => node.x = Some(self.parse_dim()?),
            "y" | "top" => node.y = Some(self.parse_dim()?),
            "anchor" => node.anchor = Some(self.parse_anchor()?),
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
            "background" => match self.advance().kind {
                TokenKind::HexColor(h) => node.background = Some(h),
                TokenKind::StringLit(s) => node.background = Some(s),
                _ => {}
            },
            "radius" => {
                if let TokenKind::Pixels(px) = self.advance().kind {
                    node.radius = Some(px);
                }
            }
            "opacity" => {
                node.opacity = Some(self.parse_expr()?);
            }
            "blend" | "blend_mode" => {
                node.blend = Some(self.parse_blend_mode()?);
            }
            "z_index" | "z" => {
                node.z_index = self.parse_signed_number()?.round() as i32;
            }
            _ => {
                self.advance();
            }
        }
        Ok(())
    }

    fn parse_signed_number(&mut self) -> Result<f64, Diagnostic> {
        let neg = if *self.peek() == TokenKind::Minus {
            self.advance();
            true
        } else {
            false
        };
        match self.advance().kind {
            TokenKind::Number(n) => Ok(if neg { -n } else { n }),
            other => Err(Diagnostic::error(
                format!("Expected number, found {other:?}"),
                self.current_span(),
            )),
        }
    }

    fn parse_time_seconds(&mut self) -> Result<f64, Diagnostic> {
        match self.advance().kind {
            TokenKind::Seconds(s) => Ok(s),
            TokenKind::Milliseconds(ms) => Ok(ms / 1000.0),
            TokenKind::Number(n) => Ok(n),
            other => Err(Diagnostic::error(
                format!("Expected time in seconds, found {other:?}"),
                self.current_span(),
            )),
        }
    }

    fn parse_bool(&mut self) -> Result<bool, Diagnostic> {
        match self.advance().kind {
            TokenKind::Ident(id) if id == "true" => Ok(true),
            TokenKind::Ident(id) if id == "false" => Ok(false),
            other => Err(Diagnostic::error(
                format!("Expected boolean (true/false), found {other:?}"),
                self.current_span(),
            )),
        }
    }

    fn parse_dim(&mut self) -> Result<DimVal, Diagnostic> {
        let neg = if *self.peek() == TokenKind::Minus {
            self.advance();
            true
        } else {
            false
        };
        match self.advance().kind {
            TokenKind::Pixels(px) => Ok(DimVal::Px(if neg { -px } else { px })),
            TokenKind::Percentage(p) => Ok(DimVal::Percent(if neg { -p } else { p })),
            TokenKind::Number(n) if !neg => Ok(DimVal::Px(n as f32)),
            TokenKind::Number(n) => Ok(DimVal::Px(-(n as f32))),
            TokenKind::Ident(id) if id == "auto" => Ok(DimVal::Auto),
            other => Err(Diagnostic::error(
                format!("Expected dimension, found {other:?}"),
                self.current_span(),
            )),
        }
    }

    fn parse_anchor(&mut self) -> Result<Anchor, Diagnostic> {
        let kind = match self.advance().kind {
            TokenKind::Ident(id) => match id.as_str() {
                "top_left" => AnchorKind::TopLeft,
                "top_center" => AnchorKind::TopCenter,
                "top_right" => AnchorKind::TopRight,
                "center_left" => AnchorKind::CenterLeft,
                "center" => AnchorKind::Center,
                "center_right" => AnchorKind::CenterRight,
                "bottom_left" => AnchorKind::BottomLeft,
                "bottom_center" => AnchorKind::BottomCenter,
                "bottom_right" => AnchorKind::BottomRight,
                other => {
                    return Err(Diagnostic::error(
                        format!("Unknown anchor '{other}'"),
                        self.current_span(),
                    ))
                }
            },
            other => {
                return Err(Diagnostic::error(
                    format!("Expected anchor identifier, found {other:?}"),
                    self.current_span(),
                ))
            }
        };

        let mut offset_x = 0.0f32;
        let mut offset_y = 0.0f32;

        if *self.peek() == TokenKind::OpenParen {
            self.advance();
            if *self.peek() != TokenKind::CloseParen {
                offset_x = match self.parse_dim()? {
                    DimVal::Px(v) => v,
                    _ => 0.0,
                };
            }
            if *self.peek() == TokenKind::Comma {
                self.advance();
                if *self.peek() != TokenKind::CloseParen {
                    offset_y = match self.parse_dim()? {
                        DimVal::Px(v) => v,
                        _ => 0.0,
                    };
                }
            }
            self.expect(TokenKind::CloseParen)?;
        }

        Ok(Anchor {
            kind,
            offset_x,
            offset_y,
        })
    }

    fn parse_blend_mode(&mut self) -> Result<BlendMode, Diagnostic> {
        match self.advance().kind {
            TokenKind::Ident(id) => match id.as_str() {
                "normal" => Ok(BlendMode::Normal),
                "add" | "additive" => Ok(BlendMode::Add),
                "multiply" => Ok(BlendMode::Multiply),
                "screen" => Ok(BlendMode::Screen),
                other => Err(Diagnostic::error(
                    format!("Unknown blend mode '{other}'"),
                    self.current_span(),
                )),
            },
            other => Err(Diagnostic::error(
                format!("Expected blend mode, found {other:?}"),
                self.current_span(),
            )),
        }
    }

    fn parse_scale_mode(&mut self) -> Result<ScaleMode, Diagnostic> {
        match self.advance().kind {
            TokenKind::Ident(id) => match id.as_str() {
                "fit" | "contain" => Ok(ScaleMode::Fit),
                "fill" | "cover" => Ok(ScaleMode::Fill),
                "stretch" => Ok(ScaleMode::Stretch),
                other => Err(Diagnostic::error(
                    format!("Unknown scale mode '{other}'"),
                    self.current_span(),
                )),
            },
            other => Err(Diagnostic::error(
                format!("Expected scale mode, found {other:?}"),
                self.current_span(),
            )),
        }
    }

    fn parse_text_node(&mut self) -> Result<TextNode, Diagnostic> {
        let start_span = self.expect(TokenKind::Text)?.span;
        self.expect(TokenKind::OpenParen)?;
        let content = match self.advance().kind {
            TokenKind::StringLit(s) => s,
            TokenKind::Ident(id) => id,
            other => {
                return Err(Diagnostic::error(
                    format!("Expected text content, found {other:?}"),
                    self.current_span(),
                ))
            }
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
                    _ => {
                        self.advance();
                    }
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
            other => {
                return Err(Diagnostic::error(
                    format!("Expected clip source path, found {other:?}"),
                    self.current_span(),
                ))
            }
        };
        self.expect(TokenKind::OpenBrace)?;

        let mut clip = ClipNode {
            src,
            duration: None,
            trim_start: None,
            trim_end: None,
            width: None,
            height: None,
            x: None,
            y: None,
            anchor: None,
            scale_mode: None,
            radius: None,
            opacity: None,
            blend: None,
            z_index: 0,
            volume: None,
            muted: false,
            fade_in: None,
            fade_out: None,
            overlays: Vec::new(),
            audio: Vec::new(),
            span: start_span,
        };

        while *self.peek() != TokenKind::CloseBrace && *self.peek() != TokenKind::Eof {
            match self.peek() {
                TokenKind::Overlay => clip.overlays.push(self.parse_overlay_node()?),
                TokenKind::Audio => clip.audio.push(self.parse_audio_node()?),
                TokenKind::Ident(id) => {
                    let prop = id.clone();
                    self.advance();
                    self.expect(TokenKind::Colon)?;
                    match prop.as_str() {
                        "duration" => clip.duration = Some(self.parse_time_seconds()?),
                        "trim" => {
                            clip.trim_start = Some(self.parse_time_seconds()?);
                            self.expect(TokenKind::DotDot)?;
                            clip.trim_end = Some(self.parse_time_seconds()?);
                        }
                        "width" => clip.width = Some(self.parse_dim()?),
                        "height" => clip.height = Some(self.parse_dim()?),
                        "x" | "left" => clip.x = Some(self.parse_dim()?),
                        "y" | "top" => clip.y = Some(self.parse_dim()?),
                        "anchor" => clip.anchor = Some(self.parse_anchor()?),
                        "scale" | "scale_mode" => clip.scale_mode = Some(self.parse_scale_mode()?),
                        "radius" => {
                            if let TokenKind::Pixels(px) = self.advance().kind {
                                clip.radius = Some(px);
                            }
                        }
                        "opacity" => clip.opacity = Some(self.parse_expr()?),
                        "blend" | "blend_mode" => clip.blend = Some(self.parse_blend_mode()?),
                        "z_index" | "z" => {
                            clip.z_index = self.parse_signed_number()?.round() as i32;
                        }
                        "volume" => clip.volume = Some(self.parse_expr()?),
                        "muted" | "mute" => clip.muted = self.parse_bool()?,
                        "fade_in" => clip.fade_in = Some(self.parse_time_seconds()?),
                        "fade_out" => clip.fade_out = Some(self.parse_time_seconds()?),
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
        Ok(clip)
    }

    fn parse_audio_node(&mut self) -> Result<AudioNode, Diagnostic> {
        let start_span = self.expect(TokenKind::Audio)?.span;
        let src = match self.advance().kind {
            TokenKind::StringLit(s) => s,
            other => {
                return Err(Diagnostic::error(
                    format!("Expected audio source path, found {other:?}"),
                    self.current_span(),
                ))
            }
        };
        self.expect(TokenKind::OpenBrace)?;

        let mut start = 0.0;
        let mut duration = None;
        let mut trim_start = None;
        let mut trim_end = None;
        let mut volume = 1.0;
        let mut volume_expr = None;
        let mut muted = false;
        let mut fade_in = None;
        let mut fade_out = None;
        let mut pan = 0.0;
        let mut loop_audio = false;

        while *self.peek() != TokenKind::CloseBrace && *self.peek() != TokenKind::Eof {
            if let TokenKind::Ident(id) = self.advance().kind {
                self.expect(TokenKind::Colon)?;
                match id.as_str() {
                    "start" => start = self.parse_time_seconds()?,
                    "duration" => duration = Some(self.parse_time_seconds()?),
                    "trim" => {
                        trim_start = Some(self.parse_time_seconds()?);
                        self.expect(TokenKind::DotDot)?;
                        trim_end = Some(self.parse_time_seconds()?);
                    }
                    "volume" => {
                        let expr = self.parse_expr()?;
                        if let Expr::Num(v) = expr {
                            volume = v as f32;
                        }
                        volume_expr = Some(expr);
                    }
                    "muted" | "mute" => muted = self.parse_bool()?,
                    "fade_in" => fade_in = Some(self.parse_time_seconds()?),
                    "fade_out" => fade_out = Some(self.parse_time_seconds()?),
                    "pan" => pan = self.parse_signed_number()? as f32,
                    "loop" => loop_audio = self.parse_bool()?,
                    _ => {
                        self.advance();
                    }
                }
            }
        }

        self.expect(TokenKind::CloseBrace)?;
        Ok(AudioNode {
            src,
            start,
            duration,
            trim_start,
            trim_end,
            volume,
            volume_expr,
            muted,
            fade_in,
            fade_out,
            pan,
            loop_audio,
            span: start_span,
        })
    }

    fn parse_overlay_node(&mut self) -> Result<OverlayNode, Diagnostic> {
        let start_span = self.expect(TokenKind::Overlay)?.span;
        self.expect(TokenKind::At)?;
        let at = self.parse_time_seconds()?;
        self.expect(TokenKind::For)?;
        let duration = self.parse_time_seconds()?;

        let mut anchor = None;
        let content = match self.peek() {
            TokenKind::Box => OverlayContent::Box(self.parse_box_node()?),
            TokenKind::Clip => OverlayContent::Clip(self.parse_clip_node()?),
            TokenKind::OpenBrace => {
                let brace_span = self.advance().span;
                if matches!(self.peek(), TokenKind::Ident(id) if id == "anchor") {
                    self.advance();
                    self.expect(TokenKind::Colon)?;
                    anchor = Some(self.parse_anchor()?);
                }

                let inner = match self.peek() {
                    TokenKind::Box => {
                        let mut b = self.parse_box_node()?;
                        if b.anchor.is_none() {
                            b.anchor = anchor;
                        }
                        OverlayContent::Box(b)
                    }
                    TokenKind::Clip => {
                        let mut c = self.parse_clip_node()?;
                        if c.anchor.is_none() {
                            c.anchor = anchor;
                        }
                        OverlayContent::Clip(c)
                    }
                    _ => {
                        let mut b = self.parse_box_body(brace_span)?;
                        if b.anchor.is_none() {
                            b.anchor = anchor;
                        }
                        OverlayContent::Box(b)
                    }
                };
                self.expect(TokenKind::CloseBrace)?;
                inner
            }
            other => {
                return Err(Diagnostic::error(
                    format!("Expected overlay block or node, found {other:?}"),
                    self.current_span(),
                ))
            }
        };

        Ok(OverlayNode {
            at,
            duration,
            anchor,
            content,
            span: start_span,
        })
    }

    fn parse_transition_node(&mut self) -> Result<TransitionNode, Diagnostic> {
        let start_span = self.expect(TokenKind::Transition)?.span;
        let name = match self.advance().kind {
            TokenKind::Ident(id) => id,
            other => {
                return Err(Diagnostic::error(
                    format!("Expected transition name, found {other:?}"),
                    self.current_span(),
                ))
            }
        };

        self.expect(TokenKind::OpenParen)?;
        let mut duration = 0.5;
        while *self.peek() != TokenKind::CloseParen && *self.peek() != TokenKind::Eof {
            if let TokenKind::Ident(id) = self.advance().kind {
                if id == "duration" {
                    self.expect(TokenKind::Colon)?;
                    duration = self.parse_time_seconds()?;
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
            TokenKind::Number(_) | TokenKind::Minus => {
                let val = self.parse_signed_number()?;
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
                        let val = self.parse_signed_number()?;
                        match id.as_str() {
                            "from" => from = val,
                            "to" => to = val,
                            "stiffness" => stiffness = val,
                            "damping" => damping = val,
                            _ => {}
                        }
                    }
                    if *self.peek() == TokenKind::Comma {
                        self.advance();
                    }
                }
                self.expect(TokenKind::CloseParen)?;
                Ok(Expr::Spring {
                    from,
                    to,
                    stiffness,
                    damping,
                })
            }
            TokenKind::Animate => {
                self.advance();
                self.expect(TokenKind::OpenParen)?;
                let mut keyframes = Vec::new();

                while *self.peek() != TokenKind::CloseParen && *self.peek() != TokenKind::Eof {
                    let from_val = self.parse_signed_number()?;
                    self.expect(TokenKind::Arrow)?;
                    let to_val = self.parse_signed_number()?;
                    self.expect(TokenKind::At)?;
                    let at_time = self.parse_time_seconds()?;

                    let duration = if *self.peek() == TokenKind::DotDot {
                        self.advance();
                        let end_time = self.parse_time_seconds()?;
                        Some((end_time - at_time).max(0.0))
                    } else {
                        None
                    };

                    keyframes.push(Keyframe {
                        from_val,
                        to_val,
                        at_time,
                        duration,
                    });
                    if *self.peek() == TokenKind::Comma {
                        self.advance();
                    }
                }
                self.expect(TokenKind::CloseParen)?;
                Ok(Expr::Animate(keyframes))
            }
            other => Err(Diagnostic::error(
                format!("Expected expression, found {other:?}"),
                self.current_span(),
            )),
        }
    }
}
