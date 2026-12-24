# Top-level build.  Build output goes to target/ (cargo).  tmp/ is shared
# scratch space and is left alone.

CARGO   ?= cargo
PYTHON  ?= python3

PHONY_A64 := exectest-a64 exectest-m68k-data debugtest-a64 exectest-be exectest-user
.PHONY: all build runtime stable test exectest $(PHONY_A64) corpus conform snapshot snapshot-update linktest srcsurvey clean

all: build

build:
	$(CARGO) build
	@$(MAKE) --no-print-directory runtime

# The m68k run-time library (runtime/README.md): Apollo's compiler run-time
# routines, transcriptions of the image's map segments, each assembled from
# runtime/m68k/<name>.s into target/runtime/m68k/<name>.o and all archived
# in libm_arith.a (`dpc --print-runtime' names it): m_arith (M$ARITH, the
# arithmetic routines dpc calls) and pas_set_build (PAS_$SET_BUILD, which
# dpc never calls; shipped for ../source's kernel link); and m_eis
# (M$EIS$LLL, syslib's integer power, not in the kernel).  The archive keeps
# its first member's name.  Built with `make build' when the m68k-elf tools
# are present; otherwise skipped with a notice.  The archive is written
# deterministically (ar D), so the output is reproducible.
M68K_AS ?= m68k-elf-as
M68K_AR ?= m68k-elf-ar
RUNTIME_SRCS := runtime/m68k/m_arith.s runtime/m68k/pas_set_build.s runtime/m68k/m_eis.s
RUNTIME_OUT := target/runtime/m68k
RUNTIME_OBJS := $(patsubst runtime/m68k/%.s,$(RUNTIME_OUT)/%.o,$(RUNTIME_SRCS))
RUNTIME_LIB := $(RUNTIME_OUT)/libm_arith.a

runtime:
	@if command -v $(M68K_AS) >/dev/null 2>&1 && command -v $(M68K_AR) >/dev/null 2>&1; then \
	  $(MAKE) -s --no-print-directory $(RUNTIME_LIB); \
	else echo "runtime: $(M68K_AS) or $(M68K_AR) not found; m68k runtime not built (skipped)"; fi
	@if [ "$$(uname -s)/$$(uname -m)" = Darwin/arm64 ]; then \
	  $(MAKE) -s --no-print-directory $(A64_RUNTIME_LIB); \
	else echo "runtime: not an arm64 macOS host; aarch64 runtime not built (skipped)"; fi

# The aarch64 run-time library (runtime/README.md, docs/aarch64.md): C
# under Apple's arm64 calling convention, runtime/aarch64/<name>.c into
# target/runtime/aarch64/libdpcrt.a (`dpc
# --print-runtime=arm64-apple-darwin' names it).  Built on an arm64 macOS
# host only for now.
A64_CC ?= clang
A64_AR ?= ar
A64_RUNTIME_SRCS := runtime/aarch64/dpcrt.c runtime/aarch64/m68k_data.c
A64_RUNTIME_OUT := target/runtime/aarch64
A64_RUNTIME_OBJS := $(patsubst runtime/aarch64/%.c,$(A64_RUNTIME_OUT)/%.o,$(A64_RUNTIME_SRCS))
A64_RUNTIME_LIB := $(A64_RUNTIME_OUT)/libdpcrt.a

$(A64_RUNTIME_OUT)/%.o: runtime/aarch64/%.c
	@mkdir -p $(@D)
	$(A64_CC) -arch arm64 -O2 -Wall -Wno-dollar-in-identifier-extension -c -o $@ $<

$(A64_RUNTIME_LIB): $(A64_RUNTIME_OBJS)
	@rm -f $@
	$(A64_AR) rcs $@ $^
	@echo "runtime: built $@"

$(RUNTIME_OUT)/%.o: runtime/m68k/%.s
	@mkdir -p $(@D)
	$(M68K_AS) -m68010 -o $@ $<

$(RUNTIME_LIB): $(RUNTIME_OBJS)
	@rm -f $@
	$(M68K_AR) rcsD $@ $^
	@echo "runtime: built $@"

# A stable dpc for other repositories (../source): built from the
# committed HEAD only, never from the working tree, so agents' unreviewed
# edits cannot leak into another repository's build.  `make stable'
# exports HEAD with `git archive' into target/stable/src, builds it there,
# and installs target/stable/bin/dpc with the runtime beside it in
# target/stable/runtime/m68k/ (where `dpc --print-runtime' looks:
# <dpc dir>/../runtime/<target>/).  target/stable/COMMIT names the
# commit.  Run it after each commit that other repositories should see.
STABLE := target/stable

stable:
	@rev=$$(git rev-parse --verify HEAD) && \
	rm -rf $(STABLE)/src && mkdir -p $(STABLE)/src $(STABLE)/bin && \
	git archive HEAD | tar -x -C $(STABLE)/src && \
	( cd $(STABLE)/src && DPC_COMMIT=$$rev $(CARGO) build --release --quiet ) && \
	$(MAKE) --no-print-directory -C $(STABLE)/src runtime RUNTIME_OUT=$(CURDIR)/$(STABLE)/runtime/m68k A64_RUNTIME_OUT=$(CURDIR)/$(STABLE)/runtime/aarch64 && \
	cp $(STABLE)/src/target/release/dpc $(STABLE)/bin/dpc.new && \
	mv $(STABLE)/bin/dpc.new $(STABLE)/bin/dpc && \
	echo $$rev > $(STABLE)/COMMIT && \
	echo "stable: $(STABLE)/bin/dpc built from $$rev"; \
	if ! git diff --quiet HEAD -- crates runtime 2>/dev/null; then \
	  echo "stable: note: the working tree has uncommitted changes; they are NOT in the stable build"; fi

test:
	$(CARGO) test
	@if [ -d tools/tests ]; then $(PYTHON) -m unittest discover -s tools/tests; fi
	$(MAKE) exectest
	$(MAKE) exectest-a64
	$(MAKE) debugtest-a64
	$(MAKE) corpus
	$(MAKE) snapshot

# Execution tests (tests/exec/README.md): dpc output run on the Musashi
# 68010 emulator, built from MUSASHI_DIR (default
# ~/src/domainos-archeology/otterlater/musashi; not part of this repo),
# linked with dpc's M$ARITH runtime (target/runtime/m68k/libm_arith.a).
# Skipped with a notice when Musashi or the m68k-elf tools are missing.
# Under a second.
exectest: build
	$(PYTHON) tools/exectest.py

# The execution tests on aarch64 (docs/aarch64.md, "Tests"): the same
# tests compiled with `dpc --target=arm64-apple-darwin' and run natively,
# with the exceptions of tests/exec/aarch64.txt.  Skipped with a notice off
# an arm64 macOS host.  About 40 seconds.
exectest-a64: build
	$(PYTHON) tools/exectest_a64.py

# The same with the m68k's data model on macOS (docs/dcc-data-model.md).
exectest-m68k-data: build
	python3 tools/exectest_a64.py --m68k-data

# The execution tests on aarch64_be-apollo-domainos (docs/aarch64.md,
# "aarch64_be-apollo-domainos"): the same tests compiled big-endian and
# EXed one after another by the SAU 31 PROM in one QEMU raspi4b run, with
# the exceptions of tests/exec/aarch64_be.txt.  Needs Homebrew llvm and
# lld, QEMU 9.2+, dtc and the sau31-prom tree ($SAU31_PROM); skipped with
# a notice without them.  Not part of `make test'.
exectest-be: build
	$(PYTHON) tools/exectest_be.py

# The same as Domain/OS user code (docs/aarch64.md, "User code").
exectest-user: build
	$(PYTHON) tools/exectest_be.py --native-user

# DWARF line information on aarch64 (`dpc -g'; docs/aarch64.md, "Debug
# information"): the same instructions with and without -g over the exec
# tests, the line rows of tests/debug-a64/lines.pas (dwarfdump), and a
# break, step and backtrace under lldb where it runs.  Skipped with a
# notice off an arm64 macOS host.  A few seconds.
debugtest-a64: build
	$(PYTHON) tools/debugtest_a64.py

# Front-end corpus test (bead domain-pascal-qia): dpc --check-only over
# Apollo's SR10.2 inserts (sys/ins/*.ins.pas) and Pascal programs, from
# CORPUS_DIR (default ~/src/domainos-archeology/sr10.2-install/install/
# ri.apollo.os.v.10.2; not part of this repo, not redistributable),
# compared with tests/corpus/baseline.txt.  Skipped with a notice when the
# install is missing.  About a second.
corpus: build
	$(PYTHON) tools/corpus.py

# Image conformance (CLAUDE.md section 6.3): every unit listed in the
# manifest is linked at its image address and compared with the image.
conform: build
	$(PYTHON) tools/conform.py manifest tests/conformance/manifest.txt

# Snapshots (tools/snapshot.py; tests/snapshots/README.md; bead
# domain-pascal-rz9q): dpc's assembly for every .pas conformance unit and
# every exec program, with its full command line, kept in the repository
# so that a machine without the image, the map or Musashi (CI) still
# checks the compiler side of `conform' and `exectest'.  `make snapshot'
# needs dpc only (part of `make test'; ten seconds or so).  `make
# snapshot-update' rewrites them, and only for a suite that passes
# (`conform', `exectest'); a snapshot change needs a reason in the
# commit message.
snapshot: build
	$(PYTHON) tools/snapshot.py check

snapshot-update: build
	$(PYTHON) tools/snapshot.py update

# Link test (CLAUDE.md section 6.4; tests/link/README.md): ../source's
# kernel is built from its Domain Pascal tree with dpc, so a module dpc
# refuses does not link.  tools/linktest.py exports ../source at
# LINKTEST_REV (default HEAD; `git archive', so other agents' uncommitted
# edits there cannot affect it) into tmp/linktest/source, compiles every
# module file of its tools/pascal_modules.py with LINKTEST_DPC as its
# Makefile would (`dpc -o'), ranks the refusal kinds, and compares the
# per-module statuses with tests/link/baseline.txt (exit 1 when a module's
# status got worse, or a module that compiled is gone).  When every module
# compiles it also runs ../source's `make domain_os check' in the scratch
# copy.  The default dpc is the stable build of the committed HEAD (`make
# stable') of the main checkout, also from a git worktree of it (which has
# no stable build of its own); LINKTEST_DPC=target/debug/dpc tests the
# working tree.  A few seconds (more once `make check' runs), and it
# depends on another repository, so not part of `make test'.  The report
# is tmp/linktest/report.txt; refresh the baseline with `python3
# tools/linktest.py run --update'.
LINKTEST_REV ?= HEAD
LINKTEST_MAIN = $(dir $(shell git rev-parse --path-format=absolute --git-common-dir 2>/dev/null))
LINKTEST_DPC ?= $(LINKTEST_MAIN)target/stable/bin/dpc

linktest:
	@if [ ! -x $(LINKTEST_DPC) ]; then echo "linktest: $(LINKTEST_DPC) not built (make stable)"; exit 2; fi
	$(PYTHON) tools/linktest.py run --rev $(LINKTEST_REV) --dpc $(LINKTEST_DPC)

# Source survey (tools/srcsurvey.py; tests/conformance/README.md): dpc over
# ../source's Pascal modules, each compiled routine compared with the
# image, the per-routine statuses compared with tests/srcsurvey/baseline.txt
# (exit 1 when a routine got worse).  At the baseline's ../source commit
# unless SRCSURVEY_REV is given (e.g. HEAD), so only dpc moves the result.
# About 10 s and it depends on another repository, so not part of `make
# test'; skipped with a notice when ../source is missing.  The full report
# is in tmp/srcsurvey/report.txt; refresh the baseline with
# `python3 tools/srcsurvey.py run --update'.
SRCSURVEY_REV ?=

srcsurvey: build
	@if [ -e ../source/.git ]; then \
	  mkdir -p tmp/srcsurvey; \
	  $(PYTHON) tools/srcsurvey.py run --baseline $(if $(SRCSURVEY_REV),--rev $(SRCSURVEY_REV)) \
	    > tmp/srcsurvey/report.txt 2>&1; rc=$$?; \
	  sed -n '/^== summary/,$$p' tmp/srcsurvey/report.txt; \
	  if [ $$rc -ne 0 ]; then tail -5 tmp/srcsurvey/report.txt; fi; \
	  exit $$rc; \
	else echo "srcsurvey: ../source not found; skipped"; fi

clean:
	$(CARGO) clean
