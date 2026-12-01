.PHONY: build clients mutter-build

build: clients
ifneq ($(strip $(MUTTER_DSC)),)
build: mutter-build
endif

clients:
	cargo build --locked

mutter-build:
	@test -f "$(MUTTER_DSC)" || { printf '%s\n' 'Set MUTTER_DSC to the Ubuntu mutter_42.9-0ubuntu9.dsc source descriptor.' >&2; exit 2; }
	@set -eu; \
	mkdir -p "$(CURDIR)/target"; \
	work=$$(mktemp -d "$(CURDIR)/target/mutter.XXXXXX"); \
	printf 'Mutter build directory: %s\n' "$$work"; \
	dpkg-source -x "$(abspath $(MUTTER_DSC))" "$$work/source"; \
	test "$$(dpkg-parsechangelog -l "$$work/source/debian/changelog" -S Version)" = 42.9-0ubuntu9; \
	if test -n "$(SCREENVEIL)"; then \
		sh "$(SCREENVEIL)/mutter/apply.sh" "$$work/source"; \
	fi; \
	for change in "$(CURDIR)"/mutter/patches/*.patch; do \
		patch --directory "$$work/source" --strip 1 --batch --forward --fuzz 0 --input "$$change"; \
	done; \
	meson setup "$$work/build" "$$work/source" -Dtests=false -Dintrospection=false; \
	meson compile -C "$$work/build"
