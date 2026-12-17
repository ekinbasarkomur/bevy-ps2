# Security

bevy-ps2 is an engine for homebrew games on a console without memory protection, plus
tools that run on your development machine. What counts as a security problem here:

- a **build tool** (`./x`, anything in `tools/`, the web page in `web/`) that can be made
  to run commands, or to read or write files outside the project, by a crafted asset
  file, file name or page address;
- an **asset loader** in the engine (`.scn`, QOI, WAV, OBJ, save files) that reads or
  writes memory out of bounds on damaged or hostile input. The loaders are written to
  return an error for any input; a crash is a bug, and on the PC and web builds it can
  matter to people who run games they did not build.

Not security problems: a game crashing the console it runs on by its own code, or
anything that needs a modified console or loader to begin with.

## Reporting

Please report privately through GitHub: **Security → Report a vulnerability** on
<https://github.com/ekinbasarkomur/bevy-ps2> (a private security advisory). Say what you
did, what happened, and which commit you used. Do not open a public issue for something
that could harm people who run the tools.

This is a small volunteer project: expect an answer within about two weeks. Only the
latest release and the `main` branch are fixed.
