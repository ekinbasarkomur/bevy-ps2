# feat/examples-ecs: what to run on the machine with Docker and the console

Older examples were moved to the engine's components (states, actions, `MoveIntent`,
properties as components), and `examples/bot` is new. No engine code changed. All of it
passes on a PC and the web and links for the console; none of it has run on one.

1. The checksums, unchanged (no engine code changed, so this is only to be sure):
   `./x ps2 quads --release --test` (0x3d83e41d), `sprites` (0x8ed348e4), `pictures`
   (0xdd665415), `cubes` (0x97fc3c44), `triangle` (0x22115fbb), `extras` (0x45d6fbfa).
2. `./x ps2 bricks --release --test`: 7 checks. It passed on a console before; since
   then its phases became a Bevy state and its controls actions. The line it prints
   must be `54 lanterns left, score 30, lives 3, 59 quads`, as on a PC before and
   after. Then play: the left stick and the d-pad steer, Cross serves, and START after
   the last life begins a new game (the wall hangs again one frame after the press).
   Note `work ... us`: the program is 256 KiB larger (1807 KiB), and three more
   systems run a frame.
3. `./x ps2 hopper --release --test`: 12 checks. It passed on a console before; now the
   engine walks the hopper by its `MoveIntent`. After the script: the stick walks,
   Cross jumps (one sound a jump, none for a press in the air), START starts again.
   Look at how it turns (a steady 12 rad/s now) and at a fall into the water (the
   hopper is under the water for one frame before it is back at the start).
4. `./x ps2 bumps --release --test`: 19 checks; the door must open on the plate and the
   finish must be reached (both triggers are found by a component from a property now).
5. `./x ps2 gleamway --release --test`: 33 checks, and its frame budget: the worst
   frame of play against 20 000 us is checked only here. The game does the same work a
   frame as before (two queries where two entity lookups were; the property rules run
   once when a level is spawned). The program is 69 KiB larger (3185 KiB of 4096).
6. `./x ps2 levels --release --test`: 20 checks, the frame buffer's checksum
   0x3401fd7b as on a PC.
7. `./x ps2 bot --release --test`: 14 checks, never run on a console. Its script counts
   in seconds, so it should pass on a PAL and on an NTSC console (both rates pass on a
   PC). On the TV: a white square, two blue ones; the nearer turns yellow, then red and
   comes; orange while it searches; "CAUGHT" in the middle when it reaches the player.
