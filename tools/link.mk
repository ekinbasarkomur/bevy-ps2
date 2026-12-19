# Link step for the PS2, run inside the toolchain's Docker image by ./x.
# Takes the Rust static library and links it with PS2SDK's startup code and C libraries.
# T is cargo's target folder: the workspace's, or that of a game outside the repository.
T ?= target
# PROFILE names the program's folder (debug or release); CARGO_PROFILE the cargo profile
# the library was built with (ps2-release for a release build, see ./x).
CARGO_PROFILE ?= $(PROFILE)
EE_BIN = $(T)/ps2/$(PROFILE)/$(NAME).elf
EE_OBJS =
EE_LIBS = -L$(T)/ps2-ee/$(CARGO_PROFILE) -l$(LIB) -ldebug -lpad -laudsrv -lmc
# Drop functions and data nothing refers to. Debug builds have no link-time optimisation,
# so without this all of Bevy's unused code would be loaded into the PS2's RAM.
EE_LDFLAGS += -Wl,--gc-sections
all: $(EE_BIN)
.PHONY: all $(EE_BIN)
include $(PS2SDK)/samples/Makefile.pref
include $(PS2SDK)/samples/Makefile.eeglobal
