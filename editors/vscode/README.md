# Crabmotion VSCode Extension

Syntax highlighting and language grammar support for Crabmotion (`.motion`) files.

---

## Installation via Ubuntu / Linux Shell Command

VSCode automatically loads extensions placed in `~/.vscode/extensions/`. No `.vsix` packaging or marketplace installation needed.

### Option 1: Direct Copy (Recommended)
Run this command from the project root:

```bash
cp -r editors/vscode/crabmotion ~/.vscode/extensions/
```

*(Or to move permanently instead of copying:)*
```bash
mv editors/vscode/crabmotion ~/.vscode/extensions/
```

### Option 2: Live Symlink (Instant Updates)
Link the folder directly so grammar tweaks immediately reflect in VSCode without re-copying:

```bash
ln -s "$(pwd)/editors/vscode/crabmotion" ~/.vscode/extensions/crabmotion
```

---

## Reload VSCode

1. In VSCode, press `Ctrl + Shift + P`
2. Run: `Developer: Reload Window`
3. Open any `.motion` file (e.g. `examples/demo.motion`) to see active syntax highlighting.
4. To enable the file icon in VSCode:
   - Press `Ctrl + Shift + P`
   - Select **Preferences: File Icon Theme**
   - Choose **Crabmotion Icons** (or keep your favorite theme—the language association also links `.motion` to the custom SVG crab badge).

---

## Uninstall

To remove the extension:

```bash
rm -rf ~/.vscode/extensions/crabmotion
```
