// @ts-check
import { defineConfig } from 'astro/config';
import starlight from '@astrojs/starlight';
import starlightLinksValidator from 'starlight-links-validator';

export default defineConfig({
	site: 'https://mietc.mieintel.dev',
	integrations: [
		starlight({
			title: 'mietc',
			description:
				'Prepare ICPC-style problems for DOMjudge: generate and verify test data, and grade every solution against its expected verdict, on Linux and Windows.',
			plugins: [starlightLinksValidator()],
			social: [{ icon: 'github', label: 'GitHub', href: 'https://github.com/mie-intel/mietc' }],
			editLink: { baseUrl: 'https://github.com/mie-intel/mietc/edit/master/web/' },
			lastUpdated: true,
			head: [
				{ tag: 'meta', attrs: { property: 'og:site_name', content: 'mietc' } },
			],
			sidebar: [
				{ label: 'Getting started', slug: 'getting-started' },
				{ label: 'Guides', items: [{ autogenerate: { directory: 'guides' } }] },
				{
					label: 'Writing a generator',
					items: [
						{ label: 'Overview', slug: 'generator' },
						{ label: 'Topic guides', items: [{ autogenerate: { directory: 'generator/topic-guides' } }] },
						{ label: 'Tutorials', items: [{ autogenerate: { directory: 'generator/tutorials' } }] },
						{ label: 'API reference', items: [{ autogenerate: { directory: 'generator/api' } }] },
					],
				},
			],
		}),
	],
});
