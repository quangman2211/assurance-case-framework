# Problem space: <project name>

Describe the world only, not the software. Every sentence here is about the environment: either how it is now (indicative) or how the customer wants it to become (optative). Anything that is your own choice belongs in the solution space.

Each row records who said it and when (BMM advises keeping this trail for Ends, Influencers, Assessments).

The owner settles this file at **gate 1** (README, Gates and slices; C-68): Goals, Objectives, R, CQ, subdomain types and the most important characteristics, in one set of A/B questions. The agent prepares every row first. A row the owner has not settled yet stays under Unknowns as quadrant ④.

## 1. Ends

The world to reach, without the means of reaching it. Terms: OMG BMM 1.3, section 8.2.

**Vision:** <long-term picture, possibly never fully reached>

| ID | Goal | Attributed to, date |
|---|---|---|
| G-1 | | |

An Objective must have a deadline and be measurable (BMM 8.2.5).

| ID | Objective | Goal | Deadline | Measure | Target | Baseline |
|---|---|---|---|---|---|---|
| O-1 | | G-… | | | | |

## 2. Influencers and Assessments

Terms: OMG BMM 1.3, sections 7.3.5, 7.3.6, 8.5.

An Influencer is something that can change whether the Ends are reached. Influencers are always neutral: record only what is true, without judging it good or bad. A sentence that directly implies a rule is not an Influencer but a Business Policy (section 3).

| ID | Influencer (describe it, do not just name it) | Internal / External | Category (BMM) | Attributed to, date |
|---|---|---|---|---|
| IF-1 | | | | |

BMM categories: external are Competitor, Customer, Environment, Partner, Regulation, Supplier, Technology; internal are Assumption, Corporate Value, Habit, Infrastructure, Issue, Management Prerogative, Resource.

An Assessment is a judgment about an Influencer's impact on the Ends. Potential Impact is Risk or Potential Reward.

| ID | Influencer | Affects Ends | Judgment | Potential Impact | Attributed to, date |
|---|---|---|---|---|---|
| AS-1 | IF-… | G-…, O-… | | Risk / Reward | |

## 3. Business Policies

Rules the customer sets, which you may not choose otherwise. Terms: OMG BMM (Directive, Business Policy).

| ID | Business Policy | Attributed to, date |
|---|---|---|
| BP-1 | | |

## 4. Domain knowledge

The environment today, before the software exists or whatever the software does. Terms: Zave and Jackson 1997, indicative statements ("assumptions", "domain knowledge").

**Actors:** <roles, number of people>

**As-is process:** <the steps, who does them, what data passes through>

**What goes into the K table.** Laws of the environment that the argument S, K ⊢ R needs: things that always hold, including the behavior of people, agents and other systems. Write them as "always …" or "when … then …". Zave and Jackson (section 5) use exactly this kind: "assumptions about human behavior", such as a person who calls a lift waiting until it arrives.

**What does not go into the K table:**
- Things that happened ("on 2 December the agent wrote a wrong sentence"). That is evidence: record it under Motivating scenarios (section 7), then point to it from the Evidence column.
- Figures about the current state ("today there are 71,015 files"). Record them with a date under As-is process; they become K only when the argument needs them, written as a law ("the number of files is larger than one agent session can read").
- A law the argument needs but which is currently false. Do not record it as if it were true. Record it under Unknowns (section 11): either narrow the R, or add another machine that makes it true. The owner chooses.

| ID | Domain knowledge | Quadrant | Evidence | Verified by, date | Used by R | Re-verification |
|---|---|---|---|---|---|---|
| K-1 | When … then … | ① | MS-…; measured; looked up with the passage address in the reference corpus | | R-… | monitor in real use / re-check when … changes |
| K-2 | When … then … | ③ | owner said, date … | owner, date … | R-… | ask again when … changes |

Quadrant column (README section Choices: four quadrants, C-52): ① is a public fact, its Evidence must carry a passage address verified with `kiem_doan`, or a measurement; ③ is a private fact, its Evidence is "owner said" with a date. When the reference corpus has no source for something, it is private (C-54). The checks accept both these English markers and their Vietnamese counterparts (D-17).

A K that no R uses is flagged yellow: it may be history recorded in the wrong place.

When the world changes, a K can stop being true. The Re-verification column records how and when to check it again: a measured K is monitored in real use; a K looked up from a source is re-checked when what it talks about changes (agent version, tool, process). A K that fails re-verification turns Proof 1 red: record it under Unknowns and ask the owner (DEOS, `isbn-9781498736282` section 30).

## 5. Phenomena

The environment's actions and states relevant to the problem, sorted by who controls them and whether the software can see them. Terms: Zave and Jackson 1997, section 4.

| ID | Phenomenon | Control |
|---|---|---|
| PH-1 | | environment-controlled, hidden / environment-controlled, shared / machine-controlled |

Accounts, permissions, data sources and the owner's manual work are all phenomena: record them here, together with what is needed from the owner.

| Phenomenon | Needed from owner | Available |
|---|---|---|
| PH-… | | |

## 6. Requirements

The environment the customer wants once the software exists. State it in the phenomena of section 5, not in terms of how the software works. Terms: Zave and Jackson 1997, optative statements.

Confirmed by, date: filled at gate 1. No slice may hold an R that is not yet confirmed.

| ID | Requirement | Confirmed by, date |
|---|---|---|
| R-1 | | |

## 7. Motivating scenarios and competency questions

Terms: Grüninger and Fox 1995, sections 2, 3.

A motivating scenario is a real story the customer ran into, with the solution the customer hopes for.

| ID | Scenario (date, source) | Expected solution |
|---|---|---|
| MS-1 | | |

A competency question is a question the software must be able to answer, drawn from a scenario. Arrange them in tiers: a higher-tier question uses the answers of lower-tier ones, so the list is not only simple lookups.

| ID | Scenario | Question | Input | Expected answer | Tier | Confirmed by |
|---|---|---|---|---|---|---|
| CQ-1 | MS-… | | | | 1 | |

## 8. Scope

- **In scope:**
- **Out of scope:**

## 9. Glossary

Every basic term needs a designation: a plain, clear explanation tied to something real in the environment (Zave and Jackson 1997, section 2). Fields follow SKOS.

| prefLabel | altLabel | definition (designation) | example | Source |
|---|---|---|---|---|
| | | | | customer's words / standard / coined |

## 10. Subdomains

Split the problem domain into subdomains and classify them. This is still problem analysis, not the solution. Terms: DDD (problem space).

The type is the owner's call at gate 1 (quadrant ④): where the competitive advantage lies, what to build and what to buy. Source holds the C row that settled it. Core subdomains point to where the first slices should go.

| ID | Subdomain | Type (core, supporting, generic) | Rationale | Source |
|---|---|---|---|---|
| SD-1 | | | | |

## 11. Unknowns

What the customer has not said yet. Each row records who will answer. This is also the gap map of the four-quadrant model: each row records its quadrant and why.

| Unknown (TBD/TBR) | Quadrant | Why this quadrant | Answered by |
|---|---|---|---|
| … | ④ | touches R-…, BP-…, risk, budget, plan, taste; or changes the Specification | owner |
| … | ③ | the reference corpus has no source; only the owner knows | owner |
| … | ① | the reference corpus has a source, not looked up yet | agent |

A ④ row has no answer or recommendation column: the options and the recommendation go into `choices.md` when the question is asked (C-34).
