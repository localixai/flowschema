import type { SiteConfig } from '@/shared/config';

// What the site knows about itself: the library's name, where the site is published, the
// repository, how a program takes the crate. It is taken from the repository (no release is
// tagged yet, and it is not on crates.io), which is what the command says.
const GITHUB = 'https://github.com/localixai/flowschema';
const URL = 'https://localix.ai/flowschema';
const DESCRIPTION =
  'Tool calls and structured output checked against JSON Schema as models write them. A Rust crate: drafts 4 to 2020-12, two dependencies, no allocation.';

const site: SiteConfig = {
  name: 'flowschema',
  // The family's pattern, "<Product>: <its line>", as the repository's description starts.
  title: 'flowschema: JSON Schema for agents',
  description: DESCRIPTION,
  url: URL,
  github: GITHUB,
  // The site is a folder of the library's repository, not a repository of its own.
  sourceDir: 'site',
  install: [['Cargo', `cargo add flowschema --git ${GITHUB}`]],
  image: {
    path: '/og.png',
    width: 2400,
    height: 1260,
    alt: 'flowschema, JSON Schema for agents: a tool call checked against its schema, and the message that says what the model must fix',
  },
  bar: {
    brand: { parent: { label: 'Localix', href: 'https://localix.ai' }, label: 'flowschema' },
    links: [
      { label: 'Docs', href: '/docs' },
      { label: 'Benchmarks', href: '/docs/benchmarks' },
      { label: 'GitHub', href: GITHUB },
    ],
    action: { label: 'Install', href: '/#start' },
  },
  maker: { label: 'Localix Lab', href: 'https://localix.ai' },
  support: { label: 'Buy us a coffee', href: 'https://buymeacoffee.com/localix' },
  footer: {
    note: 'flowschema is MIT-licensed and open source.',
    links: [
      { label: 'Docs', href: '/docs' },
      { label: 'GitHub', href: GITHUB },
      { label: 'Changelog', href: `${GITHUB}/blob/main/CHANGELOG.md` },
    ],
    ecosystem: {
      label: 'Localix Lab',
      links: [
        { label: 'All projects', href: 'https://localix.ai' },
        { label: 'Code', href: 'https://localix.ai/code' },
        { label: 'CLI', href: 'https://localix.ai/cli' },
        { label: 'Twin', href: 'https://localix.ai/twin' },
        { label: 'Plugins', href: 'https://localix.ai/plugins' },
        { label: 'flowdown', href: 'https://localix.ai/flowdown' },
        { label: 'flowschema', href: 'https://localix.ai/flowschema' },
        { label: 'flowapi', href: 'https://localix.ai/flowapi' },
        { label: 'Grammar', href: 'https://localix.ai/grammar' },
        { label: 'Privacy', href: 'https://localix.ai/privacy' },
        { label: 'X', href: 'https://x.com/localixai' },
      ],
    },
  },
  // The landing's WebSite gets these: what it is, beyond a page about it.
  jsonLd: {
    mainEntity: {
      '@type': 'SoftwareSourceCode',
      '@id': `${URL}/#crate`,
      name: 'flowschema',
      description: DESCRIPTION,
      programmingLanguage: 'Rust',
      codeRepository: GITHUB,
      license: 'https://opensource.org/licenses/MIT',
      url: `${URL}/`,
      image: `${URL}/og.png`,
      sameAs: [GITHUB],
      author: { '@type': 'Organization', name: 'Localix Lab', url: 'https://localix.ai' },
    },
    inLanguage: 'en',
  },
  // Usage statistics: Google Analytics 4, only after a visitor's yes (the lab's one property).
  analytics: {
    ga4: 'G-Q8WCW7ZLDD',
    notice: 'We count visits with Google Analytics, only with your yes, to see which pages help.',
    privacy: 'https://localix.ai/privacy',
  },
  // IndexNow: the lab's one key, on every site (lab-seo indexnow announces their pages).
  indexnow: '11254c49281269eef603b4537b75fb4c',
  llms: `> ${DESCRIPTION}`,
};

export default site;
