# Know-how: high quality 3D art from code only

Use this for any 3D game. All models, colours, movement and effects are made by programs. Nothing is
bought, downloaded or made by another service. The program [sculpt](../../sculpt/src/main.rs) shows every
step, and [tidebreakers](../../tidebreakers/play/world.gd) shows the result in a game.

## Choose the way first: drawn or real

For people, choose the drawn way of anime games unless the user asks for another. A half real face from code
looks like a doll, and no polish saves it. Example: our first Maren was half real and was rejected in every
part. The second one is drawn, and the same scene looks like a game.

## A drawn character

- **Light:** two flat steps with a clean edge. Shade changes the colour too. Example: orange turns red.
- **Ink lines:** draw the model a second time, a little larger and inside out, in a dark tone of each colour.
- **Face:** the light sees a simple egg and not the real bumps, so there is no dirty shade beside the nose.
  Small chin, tiny nose, small mouth. The shadow of the fringe is painted on the face.
- **Eyes:** large, in a real hole, with the iris deeper than the white. Lashes are a ledge that stands out.
  The lids cover the top and the bottom of the iris. An iris with white all around it stares.
- **Hair:** few big locks in two or three layers, each lock against a darker one. No thin spikes.
- **Body:** about 7 heads tall, slim arms, narrow waist. Clothes make the big shape. Example: a short wide
  jacket over a slim suit, and long coat tails.
- **Colour:** three colours and one metal. Example: orange, navy and cream with brass.
- **Painted pictures:** paint lines, stripes and folds into one big picture, and not into the corners of the
  triangles. Example: a stripe of 1 mm stays sharp on triangles of 10 mm.
- **Order:** head and hair first, seen from the front, 35, 55 and 90 degrees and from behind. Then body, then
  clothes, then small things, then the game scene.
- **Compare:** put the picture beside the best example you can find, and judge part by part. Judging your own
  picture alone is too kind.

Learned from [anime-characters](https://github.com/aimrdy/anime-characters) (MIT), which is worth reading.

### What made the third version better

- **One style for everything.** A drawn person in a realistic street looks pasted in. Draw the walls, the sea,
  the sky, the machine and the smoke with the same flat steps. Example: this change helped more than any
  change to the character herself.
- **Flat things are boxes, not soft shapes.** Houses from soft shapes look like melted wax. Example: a house
  from boxes has clean windows, shutters and stepped gables, with fewer triangles.
- **Fewer ink lines in hair.** Move the ink shell 2 cm away from the camera. Lines between locks vanish, and the
  outline of the whole hair stays (a trick of the Guilty Gear games).
- **Eye in layers:** white, flat bands of colour, shade of the lid, then one large light on the same side in
  both eyes and a small one below.
- **Hair a little darker than white,** or its shine can't be seen.
- **Body from a table of cuts,** with calf, knee and thigh. Two cones look like table legs.
- **Things with a purpose:** straps with buckles, a toe cap, a knee plate, a pocket, a print, a sole with grip.
- **Patches and moss belong in the shader.** In the corners of triangles their edges get ragged.
- **No film look.** A film curve makes flat colours dull. Use the plain one.
- **Alive:** blink every 2 to 4 seconds and when she looks elsewhere. The eyes move first, and then the head.
- **Limit how far a hair joint bends,** to about 25 degrees. Further, and the inner hair comes through.
- **Smoke is solid, small and short.** Half-clear puffs look dirty, and puffs that stay hang like rocks.
- **Behind the head:** look there too. A face painted from the front also lands on the back of the head.

Learned from [anime-pilot](https://github.com/andrewtdiz/anime-pilot) (MIT),
[polygonal-anime-modeling](https://github.com/Kagamins/polygonal-anime-modeling) (MIT) and
[Arc System Works on ink lines](https://docswell.com/s/ASW_Academy/5LVY67-GG-Toonline-Eng).

## What makes a person look like one from a big game

More detail on the clothes does not help when the body below is simple. Build in this order.

- **Bones first.** Each finger needs three bones. Elbows, shoulders, hips and knees need a helper bone that
  takes half of the turn, and the forearm one that takes the roll of the hand. Example: without the helper a
  bent elbow gets thin like a straw, or swells like a balloon.
- **Share by place, not by distance.** One rule says for each place how much each bone carries, and skin,
  suit and jacket all use it. Example: then the suit never comes through the jacket.
- **Hands:** make them open with the fingers apart. Then let the program close each finger until it touches
  the thing (`play/grip.gd`). Example: the same hand holds a rifle, a cup or a ladder with no work by hand.
  Skin at the fingertips with nails and knuckles reads better than a full glove.
- **Face:** lids with a real edge, a fold above the eye, wings of the nose, two lips and a chin that stands
  forward. The gap between the eyes is about one eye wide, and an eye takes 27 to 30 % of the face.
- **The head is one hard thing.** Everything above the jaw belongs to the head bone alone, and only the neck
  below it bends. Example: when the neck carried a part of the chin, her face got long and crooked each time
  she turned her head, and the teeth slipped out of the lips. Always look at faces in a pose, not at rest.
- **Mouth:** make the face with the mouth open, then shut it by moving the points, and keep the way back as
  an expression. Example: lips and teeth are there when she shouts, and no hole shows when she is quiet.
- **Skin and hair are not cloth.** Skin gets a soft, red edge between light and shade. Hair gets a fine, broken
  shine and a few thin strands that fell out of the big locks.
- **Cloth folds are shapes.** Folds fan out around the elbow, gather above the cuff and hang from the armpit.
  Painted folds look flat as soon as she moves.
- **Look at it in plain grey** (`CLAY=1`, with `POSE=1` to aim and `POSE=2` to duck). Paint and ink lines hide
  simple forms, from you too.
- **Too much light kills form.** Example: one strong lamp beside the camera turned a folded sleeve into flat
  orange.

## Check a person like a strict stranger

The maker is always too kind. This way of looking took Maren from "terrible in every part" to "much better".

1. Start from nothing: build all models again, and check that all files are there. Example: an old file on
   your disk can hide that the program no longer makes it.
2. Take the pictures with [close_look.sh](../kit/close_look.sh). It uses the same 15 cameras each time, in
   plain grey and painted, while she aims and while she ducks. Put the new sheet beside the old one.
3. Judge poses, never the rest pose. Example: her arm looked fine hanging down, and the cloth at the elbow
   folded into a point when she aimed.
4. Write down all faults, the worst first. Mend the first three, take the same pictures again, and repeat.
5. At last film the real fight. The first seconds are judged most strictly, because people stop there.

**It is good enough when all of this is true:**

- **Eyes** fill their opening from the front and from the side. No gap, no straight cut, no clumped lashes.
- **Mouth** open or shut: nothing comes through the cheek, and the edge of the lips is smooth.
- **Face** keeps its shape when she turns her head.
- **Hands:** each finger touches what it holds, and the thumb reads as a thumb from the side.
- **Joints:** a bent elbow or knee has a corner. It does not swell, get thin or pull the cloth into a point.
- **Hair:** no lock starts in the open with a cut end, and no skin shows between the locks.
- **Plates and straps** sit on the body and do not fold when she ducks. Tie a hard thing to one bone only.
- **Coat** bends over the hip in folds.
- **Feelings:** two of them can be told apart in a small picture.

**Measure speed fairly.** Write down if the computer is on its charger, and run the old and the new version
in turns. Example: the same game gave 98 pictures per second with the charger and 67 without it.

## Add a new person

[who.rs](../../sculpt/src/who.rs) has one entry for each person: colours, hair, face, outline of the body,
sleeves, collar and coat. All people share the bones, the grip and the rules for cloth, so a new one moves
and holds her weapon at once.

1. Give her a name, a job, a story and one sign that people remember. Example: Berit, harpoon gunner, work
   goggles on her head.
2. Copy an entry in `who.rs` and change it. Then run `cargo run --release -- models <name>` in `sculpt`.
3. Change the outline and not only the colours: height, build, hair, clothes, weapon. Fill her in black
   beside the others. You must still know who is who. Example: Maren has a tail of hair and a long coat,
   Berit is broad with short hair and bare arms, and Ione is slim with long hair and a wide collar.
4. Give her other bones in the face with `Form`: cheek, jaw, chin, length, eyes, nose and mouth. Other hair and
   colours on the same face look like one person in three costumes. Example: Berit has a broad jaw and a wide
   nose, and Ione has a long, narrow face with slim eyes. Compare the faces in plain grey, where no colour helps.
5. Make her weapon with the grip and the fore end in the same places as the others. Then the same hands fit.
6. Add her to `PEOPLE` in `play/keeper.gd`: weapon, eye colours, size, speed and power of her shots.
7. Do the whole check above for her too.

Never copy a known character. Style her to be striking by outline, face, colour, pose and movement.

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
