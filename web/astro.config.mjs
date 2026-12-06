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
				'Prepare ICPC-style problems for DOMjudge: generate and verify test data, and grade every solution against its expected verdict, on Linux, macOS and Windows.',
			logo: { dark: './src/assets/logo-dark.svg', light: './src/assets/logo-light.svg' },
			plugins: [starlightLinksValidator()],
			social: [{ icon: 'github', label: 'GitHub', href: 'https://github.com/mie-intel/mietc' }],
			lastUpdated: true,
			customCss: [
				'@fontsource-variable/plus-jakarta-sans',
				'@fontsource-variable/jetbrains-mono',
				'./src/styles/theme.css',
			],
			components: { Hero: './src/components/Hero.astro' },
			expressiveCode: {
				themes: ['catppuccin-mocha', 'catppuccin-latte'],
				styleOverrides: {
					borderRadius: '0.7rem',
					borderColor: 'var(--sl-color-hairline-light)',
					codeFontFamily: 'var(--__sl-font-mono)',
					uiFontFamily: 'var(--__sl-font)',
					codeFontSize: '0.8125rem',
					codeLineHeight: '1.7',
					codeBackground: ({ theme }) => (theme.type === 'dark' ? '#181825' : '#efe7d6'),
					frames: {
						editorTabBarBackground: ({ theme }) => (theme.type === 'dark' ? '#11111b' : '#e8dfcb'),
						editorActiveTabBackground: ({ theme }) => (theme.type === 'dark' ? '#181825' : '#efe7d6'),
						terminalTitlebarBackground: ({ theme }) => (theme.type === 'dark' ? '#11111b' : '#e8dfcb'),
						terminalBackground: ({ theme }) => (theme.type === 'dark' ? '#181825' : '#efe7d6'),
						frameBoxShadowCssValue: 'none',
					},
				},
			},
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
						{ label: 'Python generators', slug: 'generator/python' },
					],
				},
				{ label: 'Updates', items: [{ autogenerate: { directory: 'updates' } }] },
			],
		}),
	],
});
