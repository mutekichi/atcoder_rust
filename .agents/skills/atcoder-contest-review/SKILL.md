---
name: atcoder-contest-review
description: Review a completed AtCoder contest or specified problems, including solved, unfinished, and unattempted problems. Use for requests such as "ABC485を復習", "ABC485のFを復習", "ABC473見直し", or ABC/ARC/AGC contest reviews. Explain how to discover the approach and implement it effectively in Rust; review all problems unless specific problems are requested.
---

# AtCoder Contest Review

Review the user's solutions for the requested completed AtCoder contest. The goal is to improve future contest performance: simpler reasoning, faster implementation, fewer failure modes, and better choices of algorithms and data structures.

## Scope and safety

- Normalize full-width digits, case, and spaces in contest identifiers: `ABC４８５`, `abc 485`, and `abc485` all mean `abc485`. Determine the contest from the request or unambiguous conversation context; ask only if it remains ambiguous.
- If the user specifies problems (letters, titles, task IDs, or URLs), review only those problems. Multiple specified problems are allowed. Otherwise review **every problem listed on the official contest task page**, including unsolved and unattempted problems, rather than only files containing solutions. Do not silently narrow the scope to solved problems or a preferred subset.
- Locate the relevant source files. Distinguish implemented solutions, partial attempts, and template-only or absent files. Do not infer AC from the presence of code: use supplied results or accessible submission records when available, and explicitly mark unknown verdicts. Missing results should not block the review.
- Confirm from AtCoder that the contest has ended before analyzing its problems. If it is ongoing, do not analyze or solve the problems; briefly explain that AtCoder's generative-AI rules prohibit assistance during the contest.
- Treat the task as review-only unless the user explicitly asks to modify code. Follow repository instructions and approval requirements before any edit.
- Preserve the user's template conventions. Ignore generic template code, unused template imports, helper-library length, formatting, and purely cosmetic shortening unless they materially affect contest-time implementation or correctness.

## Research

- Read the local solution body or partial attempt for each target problem. Distinguish problem-specific code from injected or reusable templates. Missing code is a reason to explain an approach from scratch, not to skip the problem.
- Browse the official task list and target problem statements, checking constraints and samples before proposing an algorithm. Consult official editorials as needed to resolve the intended approach, difficult derivations, or uncertainty.
- To access an official editorial, start from `https://atcoder.jp/contests/{contest_id}/editorial` and follow the target problem's **official editorial** link. Distinguish official and user editorials. Use accepted submissions or user editorials only as supplementary evidence for a materially simpler approach or implementation, and identify them as such.
- If a statement or editorial is inaccessible, say what could not be verified; do not invent its contents or claim to have read it.
- Check constraints, intended complexity, edge cases, and whether the local implementation actually matches the intended invariant.
- Do not equate fewer lines with a better contest solution. Prefer ideas that reduce what the contestant must derive, type, debug, or remember under time pressure.

## Review criteria

For every target problem, explain the path from the statement to a workable solution:

- Which constraint, condition, small example, or reformulation suggests the key observation?
- What is the natural brute-force approach, where does it become too expensive, and what observation removes that cost? Include this progression when it helps explain discovery rather than mechanically for trivial problems.
- Why is the proposed algorithm correct, and what are its time and space complexities?
- How should it be written in Rust: data representation, main loop or recurrence, invariant, and important boundaries such as indexing and overflow?
- What concrete observation or technique should the user recognize in a future contest?

For implemented solutions, also assess:

- correctness and complexity;
- whether the chosen algorithm is the simplest practical contest approach;
- unnecessary state, special cases, branches, or data structures;
- whether a standard observation, formulation, or Rust facility makes the implementation meaningfully easier or safer;
- naming or indexing only when it obscures an invariant or is likely to cause a bug;
- reusable lessons that transfer to future contests.

Do not recommend iterator chains, abstractions, external crates, or compressed syntax merely to reduce line count. A straightforward loop is often preferable when it is faster to write or easier to verify.

For incomplete or unsuccessful attempts, identify the useful part of the existing reasoning and the specific missing observation, incorrect invariant, complexity bottleneck, or implementation gap. Explain how to bridge that gap; do not merely present the final algorithm. Do not claim to know the user's thought process when it is not recorded.

## Response

- Lead with an overall assessment and the highest-impact lessons.
- Respond in Japanese unless requested otherwise. State the selected contest and problem scope, then cover each target problem in order. A whole-contest request must include later unsolved problems as well.
- Review problems individually, but keep praise or commentary brief where the existing approach is already contest-optimal.
- For each problem, connect the key observation and its discovery clues to a concrete algorithm and implementation plan. Use more detail for unsolved problems and meaningful improvements; avoid reducing the review to a list of algorithm names or editorial summaries.
- For each suggested improvement, explain why it helps in an actual contest. Label low-impact stylistic alternatives as optional.
- Include short replacement snippets only when they clarify a materially better implementation pattern. Exclude template sections from snippets and discussion.
- Cite the official problem or editorial near claims derived from it, and link local files when useful.
- Do not edit the solutions as part of a review unless the user separately requests implementation and grants any approval required by repository instructions.
- End with a small set of concrete practice priorities drawn from this review. A review alone does not authorize file creation, commits, or push.
