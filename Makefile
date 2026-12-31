# SPDX-License-Identifier: Apache-2.0 OR MIT
#
#   make            - build the program
#   make test       - run all tests
#   make man        - check the manual page against cmn --help
#   make install    - install cmn and its manual page under PREFIX
#   make uninstall  - remove what install put there
#   make man-check  - install into an empty folder, check the page there

PREFIX  ?= /usr/local
BINDIR  ?= $(PREFIX)/bin
MANDIR  ?= $(PREFIX)/share/man/man1
INSTALL ?= install

.PHONY: all test man install uninstall man-check

all:
	cargo build --release --locked --bin cmn

test:
	cargo test --all-features

# The page man/cmn.1 is written by hand, as cmn reads its own arguments.
man:
	cargo test --test test_man

install: all
	$(INSTALL) -d "$(DESTDIR)$(BINDIR)" "$(DESTDIR)$(MANDIR)"
	$(INSTALL) -m 755 target/release/cmn "$(DESTDIR)$(BINDIR)/cmn"
	$(INSTALL) -m 644 man/cmn.1 "$(DESTDIR)$(MANDIR)/cmn.1"

uninstall:
	rm -f "$(DESTDIR)$(BINDIR)/cmn" "$(DESTDIR)$(MANDIR)/cmn.1"

man-check:
	rm -rf target/stage
	$(MAKE) DESTDIR=target/stage PREFIX=/usr install
	./scripts/check-man.sh target/stage/usr
