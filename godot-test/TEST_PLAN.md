# Test plan: does the studio process make better games?

**Question:** with the same AI, description, tools and money, is the game better when the AI follows
the [studio process](studio/STUDIO.md)?

## The two sides

| | Plain | Studio |
| --- | --- | --- |
| AI model, Godot, tools, description | Same | Same |
| Spending limit | Same | Same |
| Studio process and know-how | No | Yes |

Both run in one-off mode. If a person helped during a run, we could not tell whether the person or the
process made the difference. Guided mode gets its own test later.

## Steps

1. **Trial run:** one description, one game per side. It only shows that the setup works and what the
   money buys. One pair can't prove anything, because the same AI makes a better or worse game by luck.
2. **Real test:** three descriptions, three games per side for each, 18 games in total.
3. **Judging:** people play each pair without knowing which is which, for 30 minutes per game, and use
   the [checklists](judging/checklists.md). Half of them start with blue and half with red. Then they
   pick the one they would keep playing. Give them only the running game, because files in the folder
   show which side made it.
4. **Only after judging,** open `key.txt`.

The `studio/` folder must not change during the real test. Changes after the trial run are fine.

## What we write down

- Checklist score, out of 26
- Which game people prefer
- How long people play by choice after the 30 minutes
- Real cost, from `blue.json` and `red.json`
- What broke, written as "X doesn't work - The expected result of doing A is B, but now is C"

## Decision

- **Go on to our own engine** if the studio side is preferred in at least 7 of the 9 pairs, and in at
  least 2 of 3 for every description.
- **Change the process and test again** if it wins for only one or two descriptions.
- **Rethink the idea** if people see no clear difference.

With no real difference, 7 or more wins out of 9 would still happen by luck about 9% of the time. So a
pass is a good sign and not a proof.

## Known limits

- All art is made in code, so the test says little about characters and art quality.
- Two windows on one computer can show co-op, but not play over a bad connection.
- The three descriptions are suggestions and can be changed before the trial run.
