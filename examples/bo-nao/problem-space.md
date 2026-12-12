# Problem space: bo-nao, a book corpus for agents

Describes the world only, not the software. Rewritten from `thu-mong-nen/mong.md` (the 11/12/2026 trial) using the template.

The owner of bo-nao works in Vietnamese. Quotes are translated into English. Glossary prefLabels are the owner's own words and stay in Vietnamese; English names are in altLabel (C-67).

Source abbreviations (files in the bo-nao-phan-mem repo): M1 = `docs/1-muc-tieu-va-boi-canh.md` (goals and context); M2 = `docs/2-dong-nghiep-vu.md` (business flow); GC = `luu-tru/kham-pha/ghi-chu-tho.md` (raw notes); TM = `docs/es1/thac-mac-ban-3.md` (questions); KC = `docs/es1/khoa-cham-ban-3.json` (judgment list); UC = `luu-tru/dac-ta/tra-mot-doan-nguon/use-case.md`.

## 1. Ends

**Vision:** "so that when an agent makes a decision it has a data source to look things up in" (M1).

| ID | Goal | Attributed to, date |
|---|---|---|
| G-1 | "A brain that looks things up and answers my questions" | owner, M1 |
| G-2 | Keep ideas that come up during a session (later) | owner, M1 |
| G-3 | Know what was done in other projects (later) | owner, M1 |
| G-5 | Sell the framework to others (later) | owner, M1 |

| ID | Objective | Goal | Deadline | Measure | Target | Baseline |
|---|---|---|---|---|---|---|
| O-1 | Answer real questions correctly, with the right citation | G-1 | **none yet** | Over 50 questions (TM): number answered correctly; plus number of times the owner had to name the source | at least 80% | 03/12/2026: named once, after about 62 minutes |
| O-2 | Quote without wrong words | G-1 | **none yet** | Number of quotes with wrong words; checked by another agent, not graded by hand by the owner | 0 in 50 consecutive quotes | 02/12/2026: 31 of 32 matched |

Under BMM an Objective must have a deadline. Both lack one: moved to section 11.

## 2. Influencers and Assessments

| ID | Influencer | Internal / External | Category (BMM) | Attributed to, date |
|---|---|---|---|---|
| IF-1 | When reading the theory of a concept, one or two wrong words already change the meaning | external | Environment | owner, M1 |
| IF-2 | The owner's library is epubs rebuilt from O'Reilly pages, in English; some have translations | internal | Resource | M2 |
| IF-3 | Agents convert epub to markdown without following any standard, so tables and figures are lost | external | Technology | owner, M1 |
| IF-4 | An external reranking API exists (DeepInfra) | external | Supplier | main session, 11/12/2026 |

| ID | Influencer | Affects Ends | Judgment | Potential Impact | Attributed to, date |
|---|---|---|---|---|---|
| AS-1 | IF-1 | O-2 | One wrong word in a quote spoils the answer | Risk | owner, M1 |
| AS-2 | IF-3 | O-1 | When tables and figures are lost, questions that need a table cannot be answered | Risk | owner, M1 |
| AS-3 | (general) | O-1 | "The agent searches all over the place, not the question I need" | Risk | owner, M1 |
| AS-4 | IF-4 | O-1 | Better reranking, but the book text has to be sent outside | Risk and Reward | not assessed by anyone yet |

## 3. Business Policies

| ID | Business Policy | Attributed to, date |
|---|---|---|
| BP-1 | The owner keeps no logs and grades nothing by hand | owner, M1 |
| BP-2 | Books the owner bought are for internal use only | owner, M1 |
| BP-3 | Prefer running on the owner's machine; send book text to an external API only to a reputable provider that commits to not keeping it and not training on it | owner, M1 |
| BP-4 | If time runs out, push the deadline back rather than lower accuracy | owner, M1 |

## 4. Domain knowledge

**Actors:** the owner, one person, working 100% together with agents (GC 47).

**As-is process, when knowledge is needed:**
1. The owner opens the book, copies a passage and pastes it into the prompt.
2. The agent searches 13 translated books in markdown in `sach/` by reading files and searching text.
3. The agent goes to Drive, picks a book by folder name, downloads it and converts it to markdown itself; the next time it starts over.

Current figures: on 06/12/2026 the library had 71,015 epub files, 782 GiB, 305 books with translations (counted by the agent, M2). The markdown translations in `sach/` kept 722 of 1,630 tables and 0 of 3,908 figures (M2). A script saves each O'Reilly chapter as MHTML, builds it into an epub and uploads it to the Drive folder `Ebook-Goc` (M2).

| ID | Domain knowledge | Evidence | Verified by, date | Used by R | Re-verification |
|---|---|---|---|---|---|
| K-1 | Books in the library are epubs built from pages saved as whole chapters, so the text in the epub is the book's original text | As-is process | owner described the script, M2 | R-2 | re-check when the way epubs are built changes |
| K-2 | The library holds far more books than one agent session can read | As-is process (06/12/2026) | counted by the agent, M2 | R-4 | re-check when the library size or the agent's reading capacity changes |
| K-3 | Converting books to markdown the current way loses tables and figures | As-is process (translations in `sach/`) | M2 | R-3 | re-check when the markdown conversion changes |
| K-4 | An agent sometimes records a sentence as verbatim when it is not in the source | MS-4 | UC line 155 | R-2 | monitor in real use (`kiem_doan` reports a mismatch) |
| K-5 | Without a content index, the agent picks books by folder name and downloads many off-topic books before finding the one needed | MS-5 | M2 EV-1 to EV-11 | R-4 | re-check when the library has an index |

This table was rewritten on 12/12/2026 following the template's guidance: things that happened (02/12, 03/12) moved to Motivating scenarios MS-4, MS-5; current figures moved to As-is process; the number of manual copies has not been measured, so it sits under Unknowns rather than K.

## 5. Phenomena

| ID | Phenomenon | Control |
|---|---|---|
| PH-1 | The owner comes up with a question | environment-controlled, hidden |
| PH-2 | The question is typed as a query and sent | environment-controlled, shared |
| PH-3 | A book passage is returned with its citation | machine-controlled |
| PH-4 | The owner reads the passage and can or cannot use it | environment-controlled, hidden |
| PH-5 | The epub is present on the Drive folder `Ebook-Goc` | environment-controlled, shared (when permitted) |
| PH-6 | An agent writes a sentence carrying a citation | environment-controlled, shared (when sent for checking) |

| Phenomenon | Needed from owner | Available |
|---|---|---|
| PH-5 | Drive path, read permission, install rclone, point to the config file, click to grant Google permission | Yes (11/12/2026 trial) |
| PH-5 | Agreement on the download size each time | Asked each time |
| PH-3 | The machine running the library (Mac, Postgres) is on and reachable | Yes |

## 6. Requirements

| ID | Requirement | Confirmed by, date |
|---|---|---|
| R-1 | The owner no longer has to open the book, copy a passage and paste it into the prompt | M1 |
| R-2 | A passage that carries a citation and has passed the quote check matches the book word for word | M1; narrowed by the owner on 12/12/2026 (sentences the agent does not send for checking are not guaranteed) |
| R-3 | Tables and figures of a retrieved passage are kept | M1 |
| R-4 | The owner does not have to name the book needed | M1 |
| R-5 | When the library lacks a book, the owner is told so rather than receiving an off-topic passage | KC question 25, not yet stated directly by the owner |

## 7. Motivating scenarios and competency questions

| ID | Scenario (date, source) | Expected solution |
|---|---|---|
| MS-1 | 01/12/2026, session 31390682: "how do use cases and user stories differ, and why choose one of the two" | A verbatim passage from Wiegers, chapter 8 or chapter 20 |
| MS-2 | 02/12/2026, session 7f09bec1: "how do domain, BC and subdomain differ" | A verbatim passage from *Learning DDD* chapter 3, Millett, or *Implementing DDD* chapter 2 |
| MS-3 | 26/11/2026, session 1a96c43b: how to divide work when the whole team uses agents | "The brain does not have it" |
| MS-4 | 02/12/2026: a sentence recorded as verbatim that is not in the book (K-4) | Without a word-for-word match, no citation |
| MS-5 | 03/12/2026: 43 books downloaded, Wiegers found only after 62 minutes (K-5) | Wiegers found without anyone naming it; tables kept |

| ID | Scenario | Question | Input | Expected answer | Tier | Confirmed by |
|---|---|---|---|---|---|---|
| CQ-1 | MS-5 | Which book in the library covers this topic? | "software requirements" | Includes Wiegers *Software Requirements* | 1 | not yet |
| CQ-2 | MS-1 | Which passage answers this question? | "How do use cases and user stories differ, and when should each be used?" | Wiegers chapter 8 "Use cases and user stories" or chapter 20 | 2 (uses CQ-1) | KC question 11, approved by the owner |
| CQ-3 | MS-2 | Which passage answers this question? | "How do domain, subdomain and bounded context differ?" | One of the three sections in MS-2 | 2 | KC question 20 |
| CQ-4 | MS-3 | Does the library have a passage answering this question? | "When everyone on the team uses agents to write code, how should work be divided and managed?" | No | 2 | KC question 25 |
| CQ-5 | MS-4 | Does this sentence match the citation word for word? | A sentence and a citation | Match / no match | 1 | UC line 155 |

## 8. Scope

- **In scope:** search the books in the owner's library, return verbatim passages with citations, check quoted passages.
- **Out of scope (later):** G-2, G-3, G-5; writing answers in place of verbatim passages.

## 9. Glossary

| prefLabel | altLabel | definition (designation) | example | Source |
|---|---|---|---|---|
| thắc mắc | question; information need (IR) | What the owner needs to know to do the work, broader than the words typed into a search box | MS-1 | customer's words; IR name per *Relevant Search* section 1.3.1 |
| đoạn nguyên văn | verbatim; passage (IR) | Text copied from the book, matching word for word | | customer's words |
| chỗ trích | citation, address | Says which book and which section a passage is in | | customer's words |
| bản gốc | original epub | The English epub rebuilt from O'Reilly pages, not the publisher's release | | customer's words (M2) |
| bản dịch | translation | The Vietnamese version of an original | 305 books | customer's words |
| kho | library; document collection, corpus (IR) | All of the owner's books | K-2 | customer's words |
| bộ não | brain; knowledge base (lookup sense, not the expert-system sense); information retrieval system (IR system) | Where the agent searches the library before answering a question: send a query in, get back the most relevant verbatim passages with citations, and check whether a quoted sentence matches the book word for word. The brain does not write answers itself. For customers: "a reference library for AI that answers with citations" | CQ-1, CQ-5 | customer's words (name); IR system per *Relevant Search* section 1.3; retriever role in RAG per *Generative AI Solutions with Databricks* section 5 |
| câu tìm | query (IR) | The words the agent sends to the brain to express a question | | IR |
| khoá chấm | judgment list (IR) | A list of which passages are correct for which questions, used to measure how well the brain finds them | O-1 | IR, *Relevant Search* section 1.3.1 |

## 10. Subdomains

Not copied over yet. The existing version is `docs/3-mien-con.md` in the bo-nao-phan-mem repo (SD-1 to SD-8). When copying, drop everything about the solution and keep only the subdomains, their types and the rationale.

## 11. Unknowns

| Unknown (TBD/TBR) | Answered by |
|---|---|
| Deadlines of O-1 and O-2 | owner |
| How "answering a question" differs from "returning a verbatim passage with a citation" | owner |
| AS-4: whether sending book text to an external reranking API is acceptable under BP-3 | owner |
| Which tables and figures are needed; M2 says "the agent decides this" | agent, per scenario |
| Manual copies per month; number of failed lookups due to lost tables | measure |
| The correct results of CQ-2 to CQ-4 lack a direct statement from the owner that "this is the passage I need" | owner |
| Four different figures for "how many books" (54,465; 71,015; about 2,200; 320) | look up |
