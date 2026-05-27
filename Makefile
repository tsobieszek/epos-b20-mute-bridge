PREFIX      ?= /usr/local
BINDIR      := $(PREFIX)/bin
UDEVDIR     := /etc/udev/rules.d
MODLOADDIR  := /etc/modules-load.d
SYSTEMDDIR  := /usr/lib/systemd/user

BINARY      := target/release/epos-b20-mute

.PHONY: all build install uninstall

all: build

build:
	cargo build --release

install: $(BINARY)
	install -Dm755 $(BINARY)                  $(DESTDIR)$(BINDIR)/epos-b20-mute
	install -Dm644 70-epos-b20-mute.rules     $(DESTDIR)$(UDEVDIR)/70-epos-b20-mute.rules
	install -Dm644 uinput.conf                $(DESTDIR)$(MODLOADDIR)/uinput.conf
	install -Dm644 epos-b20-mute.service      $(DESTDIR)$(SYSTEMDDIR)/epos-b20-mute.service
	udevadm control --reload
	udevadm trigger --subsystem-match=hidraw --subsystem-match=misc
	modprobe uinput

uninstall:
	rm -f $(DESTDIR)$(BINDIR)/epos-b20-mute
	rm -f $(DESTDIR)$(UDEVDIR)/70-epos-b20-mute.rules
	rm -f $(DESTDIR)$(MODLOADDIR)/uinput.conf
	rm -f $(DESTDIR)$(SYSTEMDDIR)/epos-b20-mute.service
	udevadm control --reload

$(BINARY):
	cargo build --release
