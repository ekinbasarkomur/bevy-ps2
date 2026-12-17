# Link step, run inside the ps2dev-local Docker image by ./build.
# Takes the Rust static library and links it with PS2SDK's startup code and C libraries.
EE_BIN = target/ps2/$(NAME).elf
EE_OBJS =
# cargo names the library after the package with "-" turned into "_".
EE_LIBS = -Ltarget/ps2-ee/release -l$(subst -,_,$(NAME)) -ldebug -lpad
all: $(EE_BIN)
.PHONY: all $(EE_BIN)
include $(PS2SDK)/samples/Makefile.pref
include $(PS2SDK)/samples/Makefile.eeglobal
