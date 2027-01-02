# anime2d

Draws an HD anime picture from Rust code only. No image model, no drawing app, no picture files.
The picture is Ione, the storm caller from Tidebreakers.

    cargo run --release -- 2.5 ione.png                # 3000 x 4000
    cargo run --release -- 2.5 face.png 470,230,560,560  # only one part, to look closely

How she is made, in this order:

1. Pose. `pose/` puts our own 3D Ione in a pose and draws her in grey. Example: 12 poses in a minute, pick the clearest one.
   `cargo run --release -- ione.glb ione.txt pose.png 1200` (`ione.glb` comes from `godot-test/sculpt`)
2. Drawing. Points are placed by hand over the grey figure: `face.rs`, `body.rs`, `hair.rs`.
3. Paint. `paint.rs` and `art.rs` are the painter. Example: a fold is a piece of shade with a hard side at the crease.
4. Light. `scene.rs`: warm sky behind her, cold lightning in front, so that the edges of both sides light up.

Lessons the picture follows (read and looked at, nothing copied):

- Pose: https://tips.clip-studio.com/en-us/articles/5392
- Light from behind: https://tips.clip-studio.com/en-us/articles/10956 and https://tips.clip-studio.com/en-us/articles/10888
- Folds: https://tips.clip-studio.com/en-us/articles/1676
- Hair and skin: https://tips.clip-studio.com/en-us/articles/1233 and https://tips.clip-studio.com/en-us/articles/2974
- Card art: https://tips.clip-studio.com/en-us/articles/1632

Another pose needs new points by hand.
