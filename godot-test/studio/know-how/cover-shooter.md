# Squad cover shooters

- **Loop:** aim from behind cover, duck to reload, swap to the right fighter, fill the team attack, use
  it at the best moment, clear the wave, get stronger, repeat with a new enemy type.
- **Players expect:** a small squad with clear roles, different weapons, weak points, waves with a boss,
  a team attack with a show, upgrades between missions, and a reason to try another squad.
- **Cover:** ducking is safe but costs time. Cover breaks. Example: a tank shell destroys the wall in two
  hits, so the player must swap or shoot the shell down.
- **Weapons:** each one answers another problem. Example: the rifle hits far weak points, the shotgun
  stops what comes close, the machine gun clears small flyers.
- **Warnings:** every big attack shows where and when it lands, and has an answer. Example: a red glow
  grows on the boss's arm for 2 seconds, and breaking the arm stops the attack.
- **Boss:** has parts that break off and change the fight, in at least 3 phases.
- **Camera:** the fighter stands at one side and never covers the target. The player sees her back most
  of the time, so spend detail on hair, coat, weapon and how she moves.
- **Feel:** kick, hit mark, hit sound, sparks where the shot lands, and a short pause on a kill.
- **Common failures:** standing still with the button held, enemies that only soak up shots, effects that
  hide the target, one fighter who is always best, and characters that look alike from behind.
- **Check by script:** a bot that only holds the button must lose. A bot that ducks at warnings must win.

# High quality 3D characters

- All models are made by code. Follow [art-from-code.md](art-from-code.md), and above all its part "Check a
  person like a strict stranger".
- Design from a written character sheet first: outline, 3 main colours, one thing people remember.
- Check each model in the real game camera and light, moving: hands, face, hair, shoulders, knees, and
  where clothes meet the body. A still picture from the best side hides the problems.
- Light does half of the work: a key light, a bright rim from behind, soft shadow, and a calm background.
- Use one drawn style for people, machines and the place, so that all look like one game.
- Stop and fix one character completely before making the next one.

# A fight that looks like a big game

- **Three fighters, three answers:** each machine has one fighter who beats it best. Example: Berit breaks the
  Shellback's shield, Ione's lightning jumps through a group of Gulls, and Maren hits the glowing eye.
- **Each kind of hit has its own picture.** Weak point: a gold star, a ring and a large number. Armour: cold blue
  sparks that fly to the sides. Ground: a little water. Then the player learns the rules without reading.
- **A blast has layers:** a hard star for 0.15 s, a fast ring, fire that turns into smoke, sparks, and pieces
  with burning trails. One big glow alone looks cheap.
- **Things break off.** Example: the shield flies away over the street, and the core is open from then on.
- **Stop for a moment** (0.05 to 0.1 s) when a machine falls. The hit feels heavy.
- **Warnings are rings** that close around the thing that will shoot. Duck when the ring is small.
- **The camera stands high and behind,** so that the fighter is in the lower left and never covers the target.
- **Light versions:** only the fighter whom the player leads needs all triangles. The two beside her use a model
  with a third of them, and nobody sees it. Example: `sculpt` makes `berit.glb` and `berit_far.glb`.
- **Balance with two bots** (`--bot=hold` and `--bot=duck`), and with at least 4 seeds each. Example: one fight
  said that strength 2.2 was right. Four seeds showed that the bot that never ducks still wins at 2.4 in one of
  them. At 2.8 it lost all four, and the bot that ducks won all four.
- **No sign over the fighter.** When the player changes to another one, only her card below jumps up.
- **Small hits on one place become one number** that grows. Ten numbers on top of each other tell nothing.
- **The last picture is the one people share.** All three turn to the camera in full view, with the burning
  street behind them.
