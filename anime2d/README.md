# anime2d

Draws an HD anime picture from Rust code only. No image model, no drawing app, no picture files.
The picture is Ione, the storm caller from Tidebreakers.

    cargo run --release -- 2.5 ione.png              # 3000 x 4000
    cargo run --release -- 2 face.png 400,190,440,530  # only one part, to look closely

- `paint.rs`: the painter. Example: a lock of hair is a "ribbon" that knows how far along and across each dot is.
- `hair.rs`, `face.rs`, `body.rs`: the character. Example: the eye is white, iris, rays, pupil, lid shade, then lights.
- `scene.rs`: moon, clouds, sea, lightning and the last light.

The pose is fixed in the code. Another pose needs new points by hand.
