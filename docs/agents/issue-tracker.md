# Issue tracker: GitHub

Issues and specs for `iXialumy/grid-wm` live as GitHub Issues. Use the `gh` CLI for all operations.

## Conventions

- **Create an issue:** `gh issue create --title "..." --body "..."`. Use a heredoc for multi-line bodies.
- **Read an issue:** `gh issue view <number> --json number,title,body,labels,comments`.
- **List issues:** `gh issue list --state open --json number,title,body,labels,comments --jq '[.[] | {number, title, body, labels: [.labels[].name], comments: [.comments[].body]}]'`.
- **Sub-issue of a parent:** `gh issue create --parent <parent> ...`, or `gh issue edit <parent> --add-sub-issue <child>` (`gh` 2.94+). Older `gh`: `gh api --method POST repos/iXialumy/grid-wm/issues/<parent>/sub_issues -F sub_issue_id=<child-db-id>`. Fallback: `Part of #<parent>` at the top of the child body.
- **Blocking:** Use GitHub native issue dependencies (`gh issue create --blocked-by <n>,<n>` or `gh issue edit <child> --add-blocked-by <blocker>`, or `gh api --method POST repos/iXialumy/grid-wm/issues/<child>/dependencies/blocked_by -F issue_id=<blocker-db-id>`). Fallback: `Blocked by: #<n>` at the top of the child body.
- **Count open blockers:** `gh api repos/iXialumy/grid-wm/issues/<n> --jq .issue_dependencies_summary.blocked_by`.
- **Comment / labels / close:** `gh issue comment <n> --body "..."`, `gh issue edit <n> --add-label "..."`, `gh issue close <n>`. Always post the explanation comment before closing.

File issues only into `iXialumy/grid-wm`. Never file into `mattpocock/skills`.

## Pull requests as a triage surface

**PRs as a request surface: no.**

## Wayfinding operations

Used by `wayfinder`. The **map** is a single issue with **child** issues as tickets.

- **Map:** one issue labelled `wayfinder:map` holding Notes / Decisions-so-far / Fog.
- **Child ticket:** sub-issue linked to the map, labelled `wayfinder:<type>` (`research` / `prototype` / `grilling` / `task`). Assigned once claimed.
- **Frontier query:** `gh api --paginate repos/iXialumy/grid-wm/issues/<map>/sub_issues --jq '.[] | select(.state == "open" and (.assignees | length) == 0 and .issue_dependencies_summary.blocked_by == 0) | "#\(.number) \(.title)"'`.
- **Claim:** `gh issue edit <n> --add-assignee @me` (first write of the session).
- **Resolve:** `gh issue comment <n> --body "<answer>"`, then `gh issue close <n>`, then add a context pointer (gist + link) under the map's `## Decisions so far` heading.
