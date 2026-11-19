# Pronunciation data

`cmudict.dict` is the unmodified CMU Pronouncing Dictionary from
https://github.com/cmusphinx/cmudict (master), downloaded 2026-11-15.

Source: https://raw.githubusercontent.com/cmusphinx/cmudict/master/cmudict.dict

SHA-256: `81917843c7f44ce2b094ac63873c2c7a4cf802040792c455ba3ca406891c3d22`

135,166 pronunciation rows, including alternative pronunciations. The app indexes
words and pronunciation tails in memory and embeds the dictionary in its binary;
no network access is needed at runtime. The US English data includes names and
alternate regional readings. Dictionary word stress is a writing aid, not a claim
about the meter of a performed line.

Copyright Carnegie Mellon University. See [CMUDICT-LICENSE](CMUDICT-LICENSE).
The macOS bundle includes that license in Contents/Resources.


# Manuscript font

Courier Prime Regular and Italic are embedded as Verse's default manuscript typeface.
Source: https://github.com/google/fonts/tree/main/ofl/courierprime
Downloaded 2026-11-15 from the official Google Fonts repository, unmodified.
Copyright 2015 The Courier Prime Project Authors
(https://github.com/quoteunquoteapps/CourierPrime).
SIL Open Font License 1.1: [OFL-CourierPrime.txt](fonts/OFL-CourierPrime.txt).
The macOS bundle includes that license in Contents/Resources.

SHA-256: `72f793376f8e2841656bf21d77a5de010f2929bd6956a22ee848ad0c7eb978af`

# Draft type icons

`icons/music-note.svg` and `icons/quill.svg` are original monochrome line icons
created for Verse's compact draft list. Both use a 24px viewBox and currentColor.

`icons/settings.svg` is an original matching line icon for next-word settings.

Courier Prime Italic downloaded unmodified from the same official Google Fonts
repository on 2026-11-18, under the same SIL OFL 1.1 license.


# English word-frequency ranking

`english-frequency.txt` is the unmodified English 50,000-word frequency list
from Hermit Dave's FrequencyWords, content/2018/en/en_50k.txt (OpenSubtitles 2018),
downloaded 2026-11-19. It is embedded for offline rhyme-result ranking.
Source: https://github.com/hermitdave/FrequencyWords
SHA-256: `5351ff405b1126ef555791dd4d9798a48e3e9a501a9fc481a9da957752cfb458`
Content license: CC BY-SA 4.0. Full attribution is in
[ENGLISH-FREQUENCY-NOTICE.txt](ENGLISH-FREQUENCY-NOTICE.txt); full license in
[CC-BY-SA-4.0.txt](CC-BY-SA-4.0.txt). Both and the original dataset are included
in the app bundle's Resources directory. No runtime network or subtitle text.
