---
view: components.packages.quick-look
title: A quick look
subtitle: Convert a date with the configured adjustment inside a handler.
file: src/http/controllers/events.rs
language: rust
code: |
  use laravel::config::Section;
  use laravel::time::civil::date;
  use pharaonic_laravel_hijri::HijriConfig;

  pub async fn ramadan(hijri: Section<HijriConfig>) -> laravel::Result<String> {
      let date = hijri.converter().to_hijri(date(2024, 3, 11))?; // 1445-09-01

      Ok(date.strftime(&hijri.format, hijri.language)?) // "1 Ramadan 1445"
  }
---
