# Game music: FM or General MIDI

DOS games play their music in one of two ways, chosen in their own setup
program:

- **AdLib or Sound Blaster**: the game drives the card's FM chip itself. This
  is the sound of the original hardware, and the one that changes with the
  card (`--sb`) and the chip (`--opl`): OPL2, OPL3, ESS ESFM, Creative CQM.
- **General MIDI (MPU-401)**: the game sends notes to port 330h. A real PC
  then needed a separate synthesizer (a Roland Sound Canvas, a wavetable
  daughterboard); the card's FM chip was not involved. Bare86 plays these
  notes with a modern FM synthesizer (libADLMIDI), whose timbres can be
  chosen (`--midi-bank`; default: the FM synthesizer of Windows 95/98).

For the original experience, set the game to Sound Blaster and pick the card.
