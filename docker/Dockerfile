# ps2dev toolchain + host build tools (the upstream image ships without make).
# python3 + PyYAML: OPL's language compiler runs during its build.
FROM ps2dev/ps2dev:latest
RUN apk add --no-cache make bash git cmake python3 py3-yaml
# xorriso: builds bootable game ISOs (SYSTEM.CNF + ELF) that OPL can launch.
RUN apk add --no-cache xorriso
