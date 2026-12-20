# ps2dev toolchain + host build tools (the upstream image ships without make).
# python3 + PyYAML: OPL's language compiler runs during its build.
#
# The upstream image is named by its digest, not by `latest`, so that every build links
# against the same PS2SDK. This is what `ps2dev/ps2dev:latest` was on 2026-12-19 (the
# digest of its list of images: linux/amd64 and linux/arm64).
# To move to a newer one: `docker buildx imagetools inspect ps2dev/ps2dev:latest` prints
# the digest (or see docs/troubleshooting.md for a way without Docker); put it here with
# the date, rebuild (`docker build -t ps2dev-local docker/`) and run the console checks.
FROM ps2dev/ps2dev@sha256:252bd30657839385a58774d1a622ed78c73f1d3c31956e3827e451fa0d92dccb
RUN apk add --no-cache make bash git cmake python3 py3-yaml
# xorriso: builds bootable game ISOs (SYSTEM.CNF + ELF) that OPL can launch.
RUN apk add --no-cache xorriso
