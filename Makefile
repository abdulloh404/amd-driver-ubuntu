.PHONY: build clients mutter-build mutter-package

export MUTTER_DSC SCREENVEIL

build: clients
ifeq ($(strip $(MUTTER_PACKAGE)),1)
build: mutter-package
else ifneq ($(strip $(MUTTER_DSC)),)
build: mutter-build
endif

clients:
	cargo build --locked

mutter-build:
	@sh mutter/build.sh compile "$$MUTTER_DSC" "$$SCREENVEIL"

mutter-package:
	@sh mutter/build.sh package "$$MUTTER_DSC" "$$SCREENVEIL"
