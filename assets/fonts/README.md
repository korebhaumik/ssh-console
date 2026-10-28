# Docker reference fonts

Inter (400, 500 and 600) and JetBrains Mono (400 and 600) match the user-provided Docker
HTML designs, including the console modal. They are embedded into the native binary, so rendering does not
depend on installed fonts or a network request. The other screens retain the
existing font families. System/default fonts remain available as fallbacks.

Sources: the Google Fonts repository's `ofl/inter/Inter[opsz,wght].ttf` and
`ofl/jetbrainsmono/JetBrainsMono[wght].ttf`. Static instances were generated with
fontTools; Inter's optical-size axis is fixed at 14. The complete character sets
are retained. The corresponding OFL license files are included here and copied
into `Console.app/Contents/Resources/Licenses` by the packaging script.
