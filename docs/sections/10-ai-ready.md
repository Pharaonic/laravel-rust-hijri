## AI Ready

Hijri is AI ready. The crate ships an agent guideline and an [Agent Skill](https://agentskills.io) in the same format as the `AGENTS.md` and `.agents/skills/` of every new Laravel Rust application, so the coding agent working on your application (Claude Code, Cursor, Codex, Amp, Copilot…) knows how to use the package.

### Install

Laravel Rust doesn't discover package resources, so copy them once from the installed crate. Run this from your application's root (it needs `jq`):

```bash title="Terminal" no-line-numbers
hijri="$(cargo metadata --format-version 1 --locked | jq -r '.packages[] | select(.name == "pharaonic-laravel-hijri") | .manifest_path | rtrimstr("/Cargo.toml")')/resources/agents"
mkdir -p .agents/skills
cp -R "$hijri/skills/hijri-development" .agents/skills/
cat "$hijri/guidelines.md" >> AGENTS.md
```

The skill lands next to the framework's skills in `.agents/skills/hijri-development/`, and the guideline becomes a `## Hijri dates` section at the end of `AGENTS.md`, which the application's `CLAUDE.md` already imports. Commit both, so every agent session and every teammate gets them.

### What the Agent Learns

| Resource | Loaded | Covers |
| --- | --- | --- |
| Guideline (`resources/agents/guidelines.md`) | In every session, as part of `AGENTS.md` | The provider, the `HIJRI_*` settings, `config.converter()`, the `hijri` filter, `HijriDateRule` and `AsHijri`, with one example |
| Skill `hijri-development` | When the agent shows, validates, stores or converts Hijri dates | Setup and features, every setting, converting dates, the filter options, the rule, model columns, pitfalls and testing |

### After an Update

When you update the crate, run the `cp -R` line again to refresh the skill. Compare the `## Hijri dates` section of your `AGENTS.md` with the new `guidelines.md` and replace it if it changed, instead of appending it twice.

:::tip Edit Your Copy
The copies belong to your application. Add your own conventions to them, such as which models use `AsHijri` or the format your designers chose, the way the framework suggests for its own skills.
:::
