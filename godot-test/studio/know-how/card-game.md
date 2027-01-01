# Card and deck-building games

- **Loop:** choose a path, play a fight with cards, choose a reward, the deck gets stronger or messier.
- **Players expect:** several ways to win, rare cards, enemies that show their next move, items that
  change the rules, a map with choices, events, a shop, bosses, and something new after each run.
- **Cards:** simple text, one idea each. Depth comes from pairs. Example: "apply poison" and "double
  the poison" are both dull alone and exciting together.
- **Choices:** offer 3 cards and the option to take none. Removing cards must be possible.
- **Rules:** write them as data and small steps in one clear order, with no pictures needed. Most bugs
  here are silent. Example: a shield is removed before the damage and not after it.
- **Feel:** cards lift, fly and land. Numbers jump. The result of a card is shown before it is played.
- **Common failures:** one best deck, long fights that are already won, unclear order of effects, and
  text too small to read.
- **Check by script:** play thousands of runs with simple bots. Every card must work in some winning
  deck, and no card should be in nearly all of them. Test each rule pair with exact numbers.
