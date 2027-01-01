# Tools in this folder

- Build the game with Godot 4.8 in this folder. The program is at `GODOT_PATH`.
- Run without a window: `"$GODOT" --headless --path . --fixed-fps 60`
- Run with pictures: `xvfb-run -a "$GODOT" --path . --rendering-method gl_compatibility --audio-driver Dummy`.
  A script can save a picture with `get_viewport().get_texture().get_image().save_png(path)`.
- Godot can exit with 0 after a script error, so search the output for `SCRIPT ERROR`.
- Use only assets that you make here in code or files. Do not download any.
- This is a one-off run. Nobody will answer questions. Finish with a game that starts when Godot opens
  this folder, and write the controls in `CONTROLS.md`. Commit your work to git as you go.
