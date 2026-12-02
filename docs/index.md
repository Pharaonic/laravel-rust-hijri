---
name: Hijri

action:
  label: "View on {package.registry}"
  href: "{package.registryUrl}"

views: components.packages

breadcrumbs:
  - label: Home
    href: route:home
  - label: Packages
    href: route:packages.index
  - label: "{technology.name} Packages"
    href: "url:/packages/{technology.slug}"
  - label: "{package.name}"

card:
  topic: localization
  icon: clock
  tags: hijri islamic calendar laravel rust minijinja validation model database ramadan arabic date ai-ready agent-skills
  description: Hijri (Islamic) dates for Laravel Rust applications. Configure the day adjustment, language and time zone once, show dates with a hijri template filter, validate them in forms, and store them in model columns.

seo:
  title: "{package.fullName} - Hijri (Islamic) Dates for Laravel Rust"
  description: "{package.name} is a Laravel Rust package for Hijri (Islamic) dates: environment configuration, a MiniJinja hijri filter, a validation rule, and a model column. {package.downloadsShort}+ downloads, {package.license} licensed."
  keywords: laravel rust hijri, hijri laravel rust, islamic calendar laravel rust, hijri minijinja filter, hijri validation rule, hijri model cast, gregorian to hijri rust, ai ready, agent skills
  author: Pharaonic
  images:
    - "{package.cover}"
  openGraph:
    type: website
    siteName: Pharaonic
  twitter:
    card: summary_large_image

schema:
  "@type": SoftwareSourceCode
  name: "{package.name}"
  description: "{package.name} is a Laravel Rust package for Hijri (Islamic) dates: environment configuration, a MiniJinja hijri filter, a validation rule, and a model column."
  image: "{package.cover}"
  codeRepository: "{package.githubUrl}"
  programmingLanguage: "{package.language}"
  runtimePlatform: "{technology.name}"
  version: "{package.version}"
  datePublished: "{package.publishedAt}"
  dateModified: "{package.updatedAt}"
  license: "https://opensource.org/licenses/{package.license}"
  isAccessibleForFree: true
  sameAs:
    - "{package.githubUrl}"
    - "{package.registryUrl}"
  author:
    "@id": url:/#organization
  publisher:
    "@id": url:/#organization
  interactionStatistic:
    "@type": InteractionCounter
    interactionType: https://schema.org/DownloadAction
    userInteractionCount: "{package.downloads}"
---
