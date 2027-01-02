# Good practice for every game

Starting points, not laws. Change them when play shows something better.

## First minutes
- The player does something fun within 30 seconds. Teach by doing, one thing at a time.
- The goal is always clear. Example: "Night 3 of 7" stays on screen.

## Feel
- Every action answers at once with movement, sound and a visible effect.
- Warn before harm. Example: an enemy raises its arm before it hits.
- Forgive small mistakes. Example: a button pressed slightly too early still counts.

## Choices and growth
- Give choices with a real cost. If everybody always picks the same one, fix it.
- Add one new thing at a time, let the player learn it, then combine it with older things.
- Mix calm and tense parts. Constant action becomes dull.

## Losing
- The player understands why they lost and can try again within seconds.

## Always included
- Main menu, pause, settings for sound, controls and screen, keyboard and controller, saving where a
  session is long, difficulty options, readable text, and no information shown by colour alone.

## Look and sound
- Few colours, one light direction, one scale. The player and dangers stand out from the background.
- Every important event has its own sound. Music changes with the situation.

## Technical
- Keep rules apart from pictures, so that the game can be played by a script without a window.
- Use a fixed time step and a stored random seed, so that the same input gives the same result.
- Measure speed in the busiest scene, not in an empty one.

## Sound and music from code only

The program [tune](../../tune/src/main.rs) makes all sounds and the music from numbers, in about a second.

- **Build a sound in layers:** a click, a deep push, a hiss, a ring of metal, and the echo of the place.
  Example: a blast without its first click sounds far away.
- **Make two or three versions** of a sound that comes often, and change its height a little each time.
  Example: one rifle sound 6 times a second sounds like a sewing machine.
- **Sounds with a clear note belong to the key of the music** and never change their height. Example: a hit on a
  weak point is a high D over music in D minor.
- **Each danger has its own sound,** so that the player can duck with closed eyes.
- **Music in layers of the same length** that always run together. Example: strings before the fight, drums when
  the machines come, and the tune when the boss is there.
- **Loops:** make two rounds and keep the second one. Then the echo of the end is already in the beginning.
- **Cut below 50 Hz and open the top.** Example: our first mix was mostly rumble that a laptop can't play.
- **Put a limiter at the end** (top at -2 dB) and aim for about -14 LUFS in a clip, as video sites do.
- Claude can't hear. Measure loudness and tone, and let a person listen before you call it done.
