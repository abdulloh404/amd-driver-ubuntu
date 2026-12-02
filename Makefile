.PHONY: build clients run mutter-build mutter-package

build: clients
ifeq ($(strip $(MUTTER_PACKAGE)),1)
build: mutter-package
endif

clients:
	cargo build --locked

run:
	cargo run --locked --bin amd-driver-desktop

mutter-build:
	@sh mutter/build.sh compile

mutter-package:
	@sh mutter/build.sh package
