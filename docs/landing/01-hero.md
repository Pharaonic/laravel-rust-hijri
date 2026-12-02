---
view: components.packages.package-hero
badges:
  - label: Laravel Rust Package
    color: blue
  - label: "{package.latestVersionLabel}"
    color: green
  - label: "{package.license} License"
    color: purple
  - label: "{package.downloadsShort}+ downloads"
    color: blue
  - label: AI Ready · Agent Skills
    color: violet
eyebrow: "{package.name}"
title: Hijri dates
highlight: for Laravel Rust
buttons:
  - label: View Full Documentation
    href: "{card.docsUrl}"
    style: primary
    icon: arrow-right
  - label: View on GitHub
    href: "{package.githubUrl}"
    style: ghost
    external: true
install: "{card.install}"
labels:
  copy: Copy
  copied: Copied!
---

Register one provider and every view can print "1 Ramadan 1445" with `{{ post.created_at|hijri }}`, every form can validate a Hijri date, every model can keep one in an `AsHijri` column, and every handler gets a converter with your adjustment, all set from `HIJRI_*` environment variables. It is AI ready: the crate bundles an agent guideline and a `hijri-development` skill for your application's `AGENTS.md` and `.agents/skills/`.
