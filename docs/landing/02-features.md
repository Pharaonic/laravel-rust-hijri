---
view: components.packages.features
variant: compact
badge: Key Features
title: Everything you need for Hijri dates in Laravel Rust
subtitle: One provider, four environment variables, and the calendar of Pharaonic Hijri.
items:
  - icon: document
    title: Template Filter
    text: "`{{ post.created_at|hijri }}` prints a Hijri date in any MiniJinja view."
  - icon: shield-check
    title: Validation Rule
    text: "`#[validate(required, HijriDateRule)]` accepts only real `YYYY-MM-DD` Hijri dates."
  - icon: switch
    title: Environment Configuration
    text: Set the adjustment, format, language and time zone with `HIJRI_*` variables, so `created_at` shows your users' day.
  - icon: translate
    title: Arabic and English Months
    text: Month names in Arabic or English, per application or per date.
  - icon: database
    title: Model Columns
    text: "`AsHijri` stores the Gregorian date in a `date` column and reads it back as Hijri."
  - icon: bot
    title: AI Ready
    text: "Bundles an agent guideline and a `hijri-development` skill, so Claude Code, Cursor, Codex or Amp learn the whole package from your `.agents/skills/`."
---
