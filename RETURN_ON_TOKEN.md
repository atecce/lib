# Return on Token

2026-12-06 · Alessandro Tecce

A first measure of what building optimates with Claude cost in tokens, by language: a step costs the same in Rust as in Swift (about 1.1k tokens written, 2.8k read fresh), but Rust builds fail less often (11% against 19%) and fail where checking is cheap, on the Mac in seconds rather than in a 15-minute cloud build.

## The first run

One Claude Code conversation, 20 November to 6 December 2026, read by `tokens/tokens.pl` (atecce/lib #53). A step is one model turn; its tokens are what it wrote (thinking included) and what it read fresh (sent new or written to the cache).

| Measure | Rust | Swift |
| --- | --- | --- |
| Steps touching only this language | 2,650 | 810 |
| Output tokens a step | 1,146 | 1,075 |
| New input tokens a step | 2,772 | 2,830 |
| Build and test runs | 986 | 208 |
| Runs that failed | 109 (11%) | 39 (19%) |

Each session split at its commits, the steps since the commit before charged to it, the commit classed by the paths its `git add` named:

| Commits touching | Commits | New tokens | Mean a commit | Median a commit |
| --- | --- | --- | --- | --- |
| Rust only | 257 | 44.8M | 174k | 75k |
| Swift only | 35 | 5.9M | 168k | 33k |
| Both | 20 | 2.0M | 102k | 104k |
| Neither (SQL, shell, docs) | 63 | 7.6M | 120k | 49k |

## Reading the numbers

Rust is not cheaper per step; its return is in fewer wasted rounds, and in rounds that are cheap when they fail.

- **Failures cost differently.** A Rust error shows on the Mac in seconds, and `cargo test` runs the real logic: the Keybase client met a real Keybase service before any Swift existed. This Mac's Xcode 15.4 cannot compile the iOS app at all, so an iOS-only mistake shows only in a cloud build of about 15 minutes (build 99: a file missing from the Xcode project).
- **The hard problems were at the boundaries.** The Go runtime's preemption signal crashing on Swift's threads, the system frameworks Keybase's library needed, the project's file lists: glue between languages, not either language.
- **Per commit says little yet.** Swift commits were smaller (median 33k against 75k), and the two languages did different work: Rust carried the data, the store, the server and the clients; Swift the screens and the platform.
- **The largest saving leaves no trace.** Logic written once in Rust is not written again in Swift or SQL (the market ratios, the habits merge, the market lines), and a step never taken is never counted.

Not a controlled comparison: one conversation, one person, tasks not matched across languages.

## One long conversation

The work so far is one conversation of 16 days, compacted 12 times, and its context is its largest cost by count: about 6.3 billion tokens of cache reads against about 60 million new.

- **Every step re-reads the context.** The prompt cache makes that cheap per token (cache reads are billed at a fraction of new input), but at this length it is still most of the count.
- **Compaction trades detail for room.** Each compaction replaces the early conversation with a summary; what was decided survives, the exact words and numbers often don't, and have to be found again in files, commits and memory notes.
- **Durable context lives outside the conversation.** Commit messages, pull requests, `MODELS.md` and the memory notes carry what a fresh session needs, so shorter sessions lose little.

Open question: whether a fresh session per stack of work returns more per token than one long one. The script can answer it once there are several transcripts.

## Structure inside language models

The evidence is that syntactic structure is present inside language models, learned rather than built in, but nothing guarantees it: a model's output is probable, not proven well-formed.

| Work | Claim | Bearing here |
| --- | --- | --- |
| Chomsky, Roberts and Watumull, "The False Promise of ChatGPT", New York Times, 2023 | Language models predict likely text without the grammar that makes language possible; they cannot tell possible languages from impossible ones | The skeptical starting point: semantics without syntax |
| Hewitt and Manning, "A Structural Probe for Finding Syntax in Word Representations", NAACL 2019 | Parse-tree distances can be read off a linear transformation of a model's internal vectors | Tree structure is present inside, though no one put it there |
| Kallini, Papadimitriou, Futrell, Mahowald and Potts, "Mission: Impossible Language Models", ACL 2024 | Models trained on deliberately unnatural languages (shuffled words, counting rules) learn them less readily than natural ones | Cuts partly against the claim that models learn anything equally well |
| Piantadosi, "Modern language models refute Chomsky's approach to language", 2023 | Models acquire grammar from data, so innate grammar isn't required | The opposing view in its strongest form |
| Breiman, "Statistical Modeling: The Two Cultures", Statistical Science, 2001 | Data modeling (assume how the data arose) against algorithmic modeling (judge by prediction) | The same split as econometrics against machine learning, and as proof against test |

In this conversation, rejected Rust was almost never a syntax error; what the compiler caught was meaning encoded as types: a borrow held too long, a missing field, a value that needed mutable access.

## Types as the filter

The compiler is a filter on meaning, not on syntax: Rust's type system makes much of what a program means checkable as structure, and that is where programming language theory comes in.

- **Propositions as types (Curry–Howard).** A type is a claim and a program of that type is its proof; the more of what is meant a type states, the more a compiler proves.
- **Make illegal states unrepresentable.** Yaron Minsky's maxim from OCaml practice: design types so a wrong value can't be written down. The uniffi records here (a `Market` day holding its inputs, its ratios computed by methods) follow it.
- **Ownership is a checked claim about time.** Rust's borrow checker proves no value is changed while another part reads it; most of this conversation's 109 failed Rust builds were that proof failing.
- **A layered filter.** What types can't state is caught further out, each layer dearer: tests, then comparisons against real data, then a person. The mistakes this conversation remembers all passed the compiler: a valuation published for a month in progress, 350 rows losing their return on equity in a SQL view, a Perl line that printed keys, a `keybase ctl stop` that stopped the wrong Keybase.

The working thesis: return on token rises with how much of the intent is moved into the cheapest layer that checks itself, which argues for Rust first and thin glue.

## Next measures

- [ ] Keep every transcript: run `tokens/tokens.pl` across sessions, not just this one
- [ ] Tokens per merged pull request by language, once the stacks are merged (a merged change is the return; a commit is only a step toward it)
- [ ] Price the tokens: output, new input and cache reads at their own rates, so the cost is in dollars, not counts
- [ ] Charge cloud builds: minutes and failed builds per language, from Xcode Cloud's API
- [ ] Fresh sessions against one long one, on comparable stacks of work
- [ ] Classify failures by layer (syntax, type, borrow, test, data, person) to see where each language's mistakes are caught

## Sources

The papers are cited from memory and not opened for this note; titles, authors and years to be checked against these pages.

- [Hewitt and Manning, A Structural Probe for Finding Syntax in Word Representations (NAACL 2019)](https://aclanthology.org/N19-1419/)
- [Kallini et al., Mission: Impossible Language Models (2024)](https://arxiv.org/abs/2401.06416)
- [Breiman, Statistical Modeling: The Two Cultures (Statistical Science, 2001)](https://doi.org/10.1214/ss/1009213726)
- Chomsky, Roberts and Watumull, "The False Promise of ChatGPT", New York Times, 8 March 2023
- Piantadosi, "Modern language models refute Chomsky's approach to language", lingbuzz, 2023
- Measures: `tokens/tokens.pl` in atecce/lib (pull request #53), over this conversation's transcript
