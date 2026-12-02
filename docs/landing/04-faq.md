---
view: components.home.faq
badge: FAQ
title: "{package.name}"
highlight: Questions
subtitle: "Quick answers about installing and using {package.name}."
---

## What is {package.name}?

{card.description} It's a free, open-source {technology.name} package by Pharaonic.

## How do I install {package.name}?

Run `{package.install} --features minijinja` in your project's root directory, then add `providers.add(pharaonic_laravel_hijri::HijriServiceProvider);` to `src/app.rs`. Leave out `--features minijinja` if your application doesn't render MiniJinja views.

## What does {package.name} require?

The latest release requires {package.requiresText}.

## Which Rust version does it need?

The latest release requires {package.requiresText}. It follows the Rust version of the Laravel Rust framework.

## Which Cargo features does it have?

Two, both off by default: `minijinja` registers the `hijri` template filter, and `database` adds the `AsHijri` model column. Neither picks a database or forces MiniJinja on Inertia applications.

## Can a model column hold a Hijri date?

Yes. With the `database` feature, declare the field as `AsHijri`. The database keeps the Gregorian date in a `date` column, and the model reads it back as a Hijri date with your `HIJRI_ADJUSTMENT`, like the `AsHijri` cast of the Laravel (PHP) package.

## How do I change the day adjustment?

Set `HIJRI_ADJUSTMENT` in your `.env`. The default is `-1`, the same as the Laravel (PHP) package, and `0` uses the tabular calendar as it is.

## Is {package.name} free to use?

Yes. {package.name} is open source under the {package.license} license, so you can use it in personal and commercial projects.

## Where can I find the {package.name} documentation?

Read the [{package.name} documentation]({package.docsUrl}) for setup, configuration, and usage examples.

## How do I report a bug or contribute to {package.name}?

Open an issue or a pull request on [GitHub]({package.githubUrl}), ask in [GitHub Discussions](https://github.com/orgs/Pharaonic/discussions), or chat with us on [Discord](https://discord.gg/XQG9RhvEvf).
