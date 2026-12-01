Review the existing ctypes package and reported post-check findings.
Fix AST type narrowing and exercise required public/native fields without lint suppressions.
Keep changes within the six Python files and gate; run focused checks and the full gate.
The existing package is complete; post-check failures concern AST narrowing, stub exports, and dynamically accessed ABI fields.
Pyright, refurb and vulture pass after explicit type narrowing and public/native field checks. Focused tests exposed a dataclass AST pattern mismatch; simplifying it and reducing the line count next.
