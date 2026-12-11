# Fonts

These files are served by KFiles itself. The web client never calls Google, and
the licence files for each family sit next to them.

| Family | Used by | Weights | Licence |
| --- | --- | --- | --- |
| Space Grotesk | Ink, interface text | 400, 500 | OFL 1.1, `LICENSE-spacegrotesk.txt` |
| IBM Plex Mono | Ink, paths, sizes, mono labels | 400, 500 | OFL 1.1, `LICENSE-ibmplexmono.txt` |
| Alata | Trove, headings | 400 | OFL 1.1, `LICENSE-alata.txt` |
| Instrument Sans | Trove, interface text | 400, 500 | OFL 1.1, `LICENSE-instrumentsans.txt` |
| Source Code Pro | Trove, paths, sizes, mono labels | 400, 500 | OFL 1.1, `LICENSE-sourcecodepro.txt` |

Only the latin subset is here, because that is all the interface is written in.
The woff2 files were taken from Google Fonts; the upstream projects are
https://github.com/floriankarsten/space-grotesk, https://github.com/IBM/plex,
https://github.com/sparkbox/alata, https://github.com/Instrument/instrument-sans
and https://github.com/adobe-fonts/source-code-pro.

To add a weight or a subset, put the woff2 here and add the `@font-face` rule to
`web/src/fonts.css`. `scripts/build.ts` inlines that file with the rest of the
stylesheet.
