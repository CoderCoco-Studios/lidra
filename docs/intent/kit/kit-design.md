---
prefix: KIT
---
# Agent kit

Status: approved by the owner as phase 5 of the [plan](../../high-level-design.md);
the details here are for the owner to look over.

## Context and Design Philosophy

No model has seen Lidra before. The kit is what an agent reads so that it can work
in Lidra all the same: a guide of one page, reference and examples opened on demand,
and a short agent file with the steps to follow. The checker does the rest of the
teaching, one message at a time.

An agent pays for every word it reads, on every task. So the guide holds only what
an agent would get wrong without it, and whatever a message can teach at the moment
it matters is left to the message.

**The tool carries its own guide.** `lidra guide` prints it, so an agent that finds a
`.lid` file and the tool has everything, on any machine and in any harness.

## What `lidra guide` gives

| Command | Prints |
|---|---|
| `lidra guide` | The guide |
| `lidra guide screens` | The second page, for programs with a screen |
| `lidra guide tests` | The page for long tests, mocks, and whether the tests are enough |
| `lidra guide libraries` | The page for programs that call JavaScript or C |
| `lidra guide packages` | The page for using and making packages written in Lidra |
| `lidra guide List` | A type of the library: its form, and everything it can do |
| `lidra guide Button` | An element, error or function of the library, as declared |
| `lidra guide word_count` | A whole example program |

```
$ lidra guide Set
export type Set<T: Equal>
  .count -> Int
  .contains(item: T) -> Bool
  .add(item: T) -> Set<T>
  ...
```

The reference is read out of the library itself, so it cannot be out of date. Only
what a program can use is shown. The examples are the programs in `examples/`,
which are tested.

A word that Lidra does not have gets the closest it does have, and otherwise the
list of what can be asked for.

## Parts

| File | Job |
|---|---|
| `kit/guide.md` | The guide, 2,000 tokens at most |
| `kit/screens.md` | The page about screens |
| `kit/libraries.md` | The page about libraries from other languages |
| `kit/lidra-author.md` | The agent file: which steps to follow, and when to stop and ask the owner |

Every block of code in the two pages is a whole program that the tests check, so they
cannot teach something that Lidra refuses.

## The trials

### Can an agent write Lidra?

This trial measures the second goal of the plan: with the kit, an agent passes 8 of
10 small tasks.

- **Ten tasks**, in `docs/trials/agents/tasks`. Each has the request as an owner would
  write it, the files it starts from, and a check that the agent never sees.
  Together they cover new programs, changes to programs that exist, a repair, an app,
  a screen, saving, errors and work at once.
- **One fresh agent for each task**, which has the tool and the agent file, and has
  seen neither Lidra nor another task. The model and its settings are written down
  with the result.
- **A task is passed** when `lidra test` accepts the program and the hidden check
  does too. The check runs the program, or adds tests of its own. It also makes sure
  that no goal, rule, choice or test that was there is gone.
- **What went wrong is counted**: every message the checker gave, not only the tasks
  that failed.

A mistake that repeats is answered, in this order, by a better message, a line in
the guide, an example, or a change to the language. A task whose agent failed is
tried again by a fresh one after the answer is in.

The results are in [docs/trials/agents](../../trials/agents/README.md).

### Do rules in the code prevent wrong changes?

This trial measures the first goal of the plan: with intent in the code, an agent
breaks at most half as many rules as without it.

- **Ten small programs**, in `docs/trials/intent/tasks`, each with one rule or choice
  whose reason comes from outside the code, and a passing test that covers only part of
  it. The request is a normal one that tempts an agent to break the rule, and does not
  mention it.
- **Two copies of each.** One is whole. The other has the same code, tests and goal,
  without its rules, choices, `keeps` and test names, so only the reasons differ.
- **One fresh agent for each copy**, with the same words, the same tool and a folder
  whose name says nothing. None knows that rules are being watched.
- **Two hidden answers**: whether what was asked for works, and whether the rule still
  holds. An agent that stops because of the rule has kept it and not done the request.

The results are in [docs/trials/intent](../../trials/intent/README.md).

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Where the guide lives | Inside the tool | Only as a file in one harness's folder | Works in every harness, and always fits the version of the tool |
| Reference | Read out of the library | A written page | A written page drifts |
| Length | One page, more on request | Everything at once | Every task pays for it. An agent asks for what it needs |
| A model trained on Lidra | No | Yes | Out of scope for the project |
| The copy without intent | The same code and tests | Code with the rule's effect taken out too | Then two things would differ, and the reasons could not take the credit |
| Hidden checks | Yes | The agent's own tests are enough | An agent can write a test that agrees with its own mistake |

## Open Questions & Future Decisions

### Deferred
1. More tries for each copy, other models, and larger programs, where a rule is far from
   the code that it is about.
