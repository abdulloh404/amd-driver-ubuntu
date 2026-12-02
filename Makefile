TARGET_DIR ?= $(or $(CARGO_TARGET_DIR),target)

.PHONY: build clients run install mutter-build mutter-package mutter-install

build: clients
ifeq ($(strip $(MUTTER_PACKAGE)),1)
build: mutter-package
endif

clients:
	cargo build --locked

run:
	cargo run --locked --bin amd-driver-desktop

install:
	cargo build --locked --release --bins --target-dir "$(TARGET_DIR)"
	@sh scripts/install.sh "$(TARGET_DIR)/release" data/io.github.abdulloh404.AmdDriverUbuntu.desktop

mutter-build:
	@sh mutter/build.sh compile

mutter-package:
	@sh mutter/build.sh package

mutter-install:
	@sh mutter/build.sh install
