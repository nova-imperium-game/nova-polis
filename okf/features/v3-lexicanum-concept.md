---
type: Specification
title: Lexicanum for V3 - layered explanations generated from the rules
description: How the Lexicanum is prepared for v3 - three layers (hint, article, derivation), article types for things, rules, traits, means, laws, advisors and guides, stubs for what is not opened, generation from data, nested tooltips, coverage tests, and what changes in the existing Lexicanum.
tags: [v3, design, lexicanum]
status: draft
generated: { by: "agent:claude", at: "2026-12-09T16:41:09Z" }
---

# Lexicanum for V3

**[E]** Owner, 2026-12-06: the Lexicanum must be prepared for the new
systematics ([Lexicanum](https://github.com/nova-imperium-game/nova-imperium/blob/main/okf/features/lexicanum.md) describes stage 1 to 3,
[Lexicanum texts](https://github.com/nova-imperium-game/nova-imperium/blob/main/okf/features/lexicanum-texts.md) the review of the words;
the Lexicanum shows only the essential first, [The first hours](/features/v3-first-hours.md)).
Models: the Civilopedia (every term links) and the encyclopedia of
Crusader Kings 3 (tooltips with tooltips, mod content explained in the
same place).

## 1. Three layers, one source

**[V]**

| Layer | Where | Content |
|---|---|---|
| **Hinweis** | tooltip on hover | one line in words, the number and its **breakdown** (the ledger's facts and their weights, or the modifiers of a rule) |
| **Artikel** | Lexicanum panel and page | the rule in words first, then the formula, the table of levels, what it touches, what touches it |
| **Herleitung** | inside the article, folded | the full derivation, the constants of the rule, the list of facts that count, links to the data |

The three read the same source (the rule's data), so no text can disagree
with the game. A tooltip's terms are links; hovering a term in a tooltip
opens its Hinweis (CK3), a click opens its article. „Warum?“ on a number
opens the Hinweis of its chain
([The ledger](/features/v3-systemic-interplay.md)).

## 2. Article types

**[V]** The types the new systems need, beside the existing articles of
catalog entries and missions:

| Type | Example | Generated from |
|---|---|---|
| **Ding** | building, ship, research (existing) | catalog |
| **Regel** | how pollution works, how a battle runs, how a price moves | rule definitions |
| **Eigenschaft** | a trait of a person, world or squadron, what it weighs and what it costs | trait data |
| **Mittel** | force, mercy, secrecy, … : what it does, which rules lock it | means data |
| **Gesetz und Herrschaftsform** | laws, forms of rule, their gain and price, how each kind of world takes them | law data |
| **Rat und Sitz** | each seat, his domain, what he advises, acts on and leaks | seat data |
| **Ereignis** | a type of director event and its causes | rule data |
| **Anleitung** | „Wie fange ich mit Handel an?“, per career, per stage; short, in steps | written, reviewed |
| **Begriff** | a one-line glossary entry (Kommando, Lage, Herold, Hof) | glossary |

Traits, means, laws, seats and events are **data**, so their articles are
generated; only the Anleitungen are written by hand, which keeps the
effort of a new system small and the texts consistent.

## 3. Stage and spoilers

**[V]**

* Below its stage an article is a **stub**: title, one sentence what it
  is, and what opens it (no numbers). With „Alles zeigen“ the stubs are
  greyed entries; without it they are not listed but still resolve from a
  link.
* Opening a system opens its articles; a first open of an article
  of a new system raises a note in the Kommando („Neu im Lexicanum“).
* The Lexicanum stays honest: what is secret in the game (hidden traits of
  others, the leaks) is never in an article as a fact about a person, only
  as a rule.

## 4. Guides and personal hints

**[V]** Stage 3 of the Lexicanum has guides and personal hints
([Lexicanum](https://github.com/nova-imperium-game/nova-imperium/blob/main/okf/features/lexicanum.md)). For v3 they follow the careers: each
career has a guide per stage (what to do next, what to watch, which seat to
hire), and the hints name the player's own situation („Dein Lager an
Deuterium fällt unter die Reichweite von vier Tagen“). The Kommando's
„Warum?“ and the Anleitungen share one text, written once.

## 5. Tests, so it cannot rot

**[V]** Deterministic checks for the CI gate ([Test strategy](https://github.com/nova-imperium-game/nova-imperium/blob/main/okf/ops/testing.md)):

* **Coverage:** every trait, means, law, form of rule, seat, event kind and
  catalog entry has an article, and every article has at least the layers
  Hinweis and Artikel; a new data row without text fails.
* **Links:** every term in a text resolves to an article (a broken link
  fails); a link below the player's stage resolves to the stub.
* **Numbers:** every number in a Hinweis is produced from the rule's data;
  a test recomputes it from the state and compares.
* **Breakdown:** every value of the interface that comes from a rule has
  a breakdown (a lint over the view definitions), so no unexplained number
  appears.
* **Stage:** an article below the stage shows no numbers (the stub rule).

## 6. What changes in the existing Lexicanum

**[V]** The articles stay. Added: the layer structure, the types of
section 2, generated articles for the data kinds, stubs, nested tooltips,
the coverage tests. The words-before-formulas rule and the keyword
review of [Lexicanum texts](https://github.com/nova-imperium-game/nova-imperium/blob/main/okf/features/lexicanum-texts.md) apply to the
new types: nothing a player reads is written by the assistant without the
owner's confirmation [V], also generated texts, so the **templates** of the
generation are what the owner reviews, not every article.

## 7. Open

* **[U]** The templates of the generated articles (to review with the
  owner); the words for the layers („Hinweis“, „Artikel“, „Herleitung“ are
  placeholders).
* **[U]** Whether the Lexicanum is the only place for the glossary or
  also a first-run overlay.

## Abuse potential

* **Leaking hidden information through articles or tooltips:** a Hinweis
  breakdown lists only facts the player knows (the reader's knowledge,
  as in the Späher's reports); a hidden trait of another person is not
  named. Test: a breakdown of an opinion lists no fact the player has no
  access to.
* **The stub as a hint of what others have opened:** a stub is the same
  for everyone and says nothing about other players' progress.
* **Tooltip numbers disagreeing with the server:** every number is
  produced by the shared rules (the limits and shared checks of
  [Limits and shared checks](https://github.com/nova-imperium-game/nova-imperium/blob/main/okf/architecture/limits.md)); test: the number
  of the tooltip equals the number the server uses.
