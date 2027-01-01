# Changelog

## 0.2.0

- An accurate agent with 20 readings now reaches `Stable`.
- A dissolving or dissolved agent stays so.
- `speak` keeps its text (`CharacterAction::text`).
- Non-finite values are refused; `observe`, `predict` and `teach` return `bool`.
