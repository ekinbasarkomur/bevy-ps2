# feat/vram: what to run on the machine with Docker and the console

The feature itself is off-console only (more video memory on a PC and the web). On the
console there is one thing to confirm: nothing changed.

1. The checksums, unchanged:
   `./x ps2 quads --release --test` (0x3d83e41d), `sprites` (0x8ed348e4), `pictures`
   (0xdd665415), `cubes` (0x97fc3c44), `triangle` (0x22115fbb).
2. `./x ps2 rally --release --test` (7 checks) and `./x ps2 scene --release --test` (18):
   textured meshes through VU1; the TEX0 write there now goes through `write_far`, which
   must come out as before. Look at the TV: textures as before. Compare `work ... us`
   and the program size printed by the build with the last release: no change expected.
3. `./x ps2 bigvram --release --test`: must first print the note that `vram_mb` is for
   the PC and the web, then run as a PS2: `mode: a PS2's 4 MB of video memory (1520 KB free
   for textures)`, 9 checks pass, `framebuffer crc32 = 0xdd0c3428` as on the PC with
   `PS2_VRAM_MB=4` (the ball is a textured mesh, so the checksum may differ on a console;
   the checks are what counts). On the TV: three framed tiles in a row, a ball below.
4. Not checked here: `tools/matrix` (needs bash 4) with the new example; the release
   workflow's copy of `<example>.memory.json`.
