# Know-how: high quality 3D art from code only

Use this for any 3D game. All models, colours, movement and effects are made by programs. Nothing is
bought, downloaded or made by another service. The program [sculpt](../../sculpt/src/main.rs) shows every
step, and [tidebreakers](../../tidebreakers/play/world.gd) shows the result in a game.

## Shape

- Describe each part as a soft shape, and melt the shapes together. Example: a nose melts into the cheeks,
  so the face has no seams. Boxes and balls stuck together always look cheap.
- Make thin parts as sheets and hair as many swept locks. Example: a coat is one sheet with folds.
- Spend the detail where people look. Example: 0.5 mm steps at the eyes, 3 mm steps on the coat.
- Give cloth folds, edges, seams and a rim. Give metal rivets, dents and rounded edges, because edges catch
  the light.
- Remove triangles that don't change the shape. Example: 2.4 million became 360,000 with no visible loss.

## Colour and light

- Paint colour by place. Example: rust starts at edges and low parts, and moss grows on upper sides.
- Measure how closed in each point is, and save it in the model. Folds and the neck get soft shadows.
- Use one light function for the whole game, so that all things look like one world.
- Use a cold light against a warm light. Example: blue storm light on her back and an orange lantern.
- Wet ground, mist and rain join the character to the place.

## Movement

- Give the model bones, and say where hands, feet and eyes should be. The program bends the joints.
  Example: both hands stay on the rifle wherever she aims.
- All layers of clothing must follow the same bones. If not, the shirt comes through the coat.
- Hair and coat tails swing behind the body, and keep out of the legs.
- Add a kick, a shake and a lean to every hit. Feet stay where they are planted until the next step.

## Look before you go on

1. Look at the shape in plain grey first, from the front, side, back and close to the face.
2. Then look at it in the real light of the game, from the real game camera.
3. Then look while it moves: aiming, ducking and turning show holes that a still pose hides.
4. Write down what looks wrong in each picture, mend it, and take the same picture again.

Make original characters. When a design looks like a known one, change hair, colours, clothes and signs.
