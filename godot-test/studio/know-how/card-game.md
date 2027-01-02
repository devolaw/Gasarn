# Card and deck-building games

- **Loop:** choose a path, play a fight with cards, choose a reward, the deck gets stronger or messier.
- **Players expect:** several ways to win, rare cards, enemies that show their next move, items that
  change the rules, a map with choices, events, a shop, bosses, and something new after each run.
- **Cards:** simple text, one idea each. Depth comes from pairs. Example: "apply poison" and "double
  the poison" are both dull alone and exciting together.
- **Choices:** offer 3 cards and the option to take none. Removing cards must be possible.
- **Rules:** write them as data and small steps in one clear order, with no pictures needed. Most bugs
  here are silent. Example: a shield is removed before the damage and not after it.
- **Map:** when one choice closes other roads, say so before the player chooses, and show closed roads
  differently from roads that are open later. Let most roads join again. Test every map: each point can
  be reached from some start.
- **Feel:** cards lift, fly and land. A card under the pointer grows at once, in under 0.1 seconds, and
  the cards beside it stay calm. Moving fast over the hand must not start animations on top of each
  other. Numbers jump. The result of a card is shown before it is played.
- **Common failures:** one best deck, long fights that are already won, unclear order of effects, and
  text too small to read, and
  a map point that looks open but can't be clicked.
- **Check by script:** play thousands of runs with simple bots. Every card must work in some winning
  deck, and no card should be in nearly all of them. Test each rule pair with exact numbers.
