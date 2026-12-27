# Addiction

Why a substance (or a game, a bet, a feed) keeps being taken after it has
stopped being worth it. The pharmacology of each drug ([Alcohol](ALCOHOL.md),
[Smoking](SMOKING.md), [Cannabis](CANNABIS.md)) says what it does at the
synapse; addiction is what learning does with that, and learning is where
the body and the mind meet.

## Learning from reward

**Skinner** (The Behavior of Organisms, 1938) showed behaviour shaped by its
consequences: an act followed by reward is repeated (operant conditioning).
How the reward is scheduled matters more than its size: a reward on a
**variable ratio**, after an unpredictable number of tries, builds the most
persistent behaviour and the slowest to extinguish. A slot machine is one;
so, roughly, is a cigarette whose relief comes and goes, or a feed that
sometimes has something.

**Pavlov** showed cues acquiring the power of what they predict: the bell
salivated for. The lighter, the bar, the hour of the day become triggers
in their own right.

## Dopamine as a teaching signal

Wolfram **Schultz**, recording single dopamine neurons in monkeys in the
1990s, found they don't fire for reward as such. They fire for reward
**better than expected**; once a cue predicts the reward, they fire for the
cue instead, and they dip below their resting rate when a predicted reward
fails to come. That is exactly the **temporal-difference error** of
reinforcement learning (Sutton and Barto): δ = r + γV(s′) − V(s), the
difference between what happened and what was predicted, the quantity an
agent learns from. The brain's reward circuit computes the learning
algorithm's teaching signal.

Every drug of abuse raises dopamine in the nucleus accumbens, by its own
route (alcohol and cannabis by disinhibition, nicotine by opening
receptors on dopamine neurons, cocaine by blocking its reuptake). So each
dose delivers a prediction error **no learning can cancel**: natural
rewards stop surprising once they're predicted, but the drug's dopamine
arrives whatever was expected. The value the brain assigns to the drug and
to everything that predicts it keeps climbing. In machine-learning terms,
a reward hack: the agent has found a way to write to its own reward signal.

## Wanting, liking and habit

- **Wanting is not liking.** Kent Berridge and Terry Robinson separated the
  two: dopamine drives wanting (incentive salience, the pull toward a
  cue), while liking (pleasure) runs on opioid and endocannabinoid
  "hotspots" that drugs don't sensitise. With repetition wanting grows
  while liking stays or fades: the addict wants more what pleases less.
- **From goal to habit.** Control shifts from the ventral striatum
  (goal-directed: I do this for that) to the dorsal striatum (habit: the
  cue triggers the act). Habits run without consulting the value of their
  outcome; that's their efficiency, and the trap.
- **The prefrontal cortex**, which weighs the future against the present,
  is weakened by the drugs and by the stress of dependence: less able to
  overrule the habit just as the habit grows stronger.

## The opponent process

Richard Solomon and John Corbit (1974): every strong feeling calls up its
opposite to restore balance, and with repetition the opposite grows while
the first shrinks. George Koob extended it to **allostasis**: the brain's
stress systems (corticotropin-releasing factor, dynorphin) are recruited
against the drug, and the set point itself moves. Use passes from
**positive reinforcement** (taking it for the high) to **negative
reinforcement** (taking it to stop feeling bad): withdrawal's dysphoria is
the opponent process left unopposed. This is the tolerance and withdrawal
in each entry, seen from the whole person.

## The psychological and the social

The circuits are the mechanism; whether they're caught depends on life.

- **Rat Park** (Bruce Alexander, around 1980): rats alone in bare cages
  drank morphine water readily; rats in a large, social enclosure mostly
  didn't. The study has replication problems, but its point stands in
  people.
- **Vietnam** (Lee Robins, 1974): many American soldiers used heroin and
  were dependent in Vietnam; back home, away from its cues and its
  stresses, most never became addicted again, far fewer relapsing than
  addicts treated at home. Context is half the habit.
- Trauma, isolation, other mental illness and early exposure raise the risk
  greatly; genes account for something like half of it across studies.

Whether addiction is a **disease** (the brain changed, measurably) or
**learning** (deep habits, which is what such brains do), or a choice under
narrowed options, is argued; the positions agree on the mechanism and
differ on emphasis and on what helps. They meet in this: the circuits that
make it are the circuits of all learning, which is why it can be learned
out of, slowly.

## Reversibility

Receptors return in weeks to months (see each entry). The learning doesn't
unlearn so easily: extinction doesn't erase a conditioned response, it
lays a new memory over it, and the old one returns under stress, in the old
place, or after one dose (**reinstatement**). Cue-induced craving can even
grow for weeks after stopping ("incubation of craving"). So recovery is
less a cure than a new habit outcompeting an old one, which is what the
treatments that work have in common: changing the context, rewarding
abstinence (contingency management, Skinner directly applied), and
medicines that blunt the reward or the withdrawal while the new habit
forms.
