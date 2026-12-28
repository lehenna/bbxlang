# Security policy

bbxlang renders content written by users, so a way to get HTML, script, an
unsafe URL or unsafe CSS past the renderer is a security bug. So is a panic,
a hang or unbounded memory use on some input.

## Supported versions

Only the latest release receives security fixes.

| Version | Supported |
| --- | --- |
| 0.8.x | Yes |

## Reporting a vulnerability

Please **do not open a public issue**. Report it privately through
[GitHub's private vulnerability reporting](https://github.com/Lehenna/bbxlang/security/advisories/new)
(the "Report a vulnerability" button in the repository's Security tab).

Include, if you can:

- a minimal `.bbx` source (and data, if it matters) that shows the problem;
- the HTML it produces, and what you expected instead;
- the bbxlang version and which crates or npm packages you use.

You should get an answer within a week. Once a fix is released, the advisory is
published with credit to you, unless you prefer to stay anonymous.

What the renderer guarantees, and what it leaves to you, is described in
[docs/security.md](docs/security.md).
