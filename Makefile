MAKEFILE_PATH		:= $(realpath $(firstword $(MAKEFILE_LIST)))
GIT_ROOT		:= $(shell dirname $(MAKEFILE_PATH))
SRC_ROOT		:= $(GIT_ROOT)/src
TEST_ROOT		:= $(GIT_ROOT)/test
MANPAGE_DIR		:= $(GIT_ROOT)/man
ORIGINAL_MANPATH	:= $(MANPATH)
TARGET_MANPATH		:= $(HOME)/opt/man
export MANPATH		:= $(MANPATH):$(MANPAGE_DIR)


run: cls
	cargo run

build: cls
	cargo build

env: man check-man
	@printf '\nexport MANPATH=%s\n' "$(ORIGINAL_MANPATH):$(MANPAGE_DIR)"

man: purge $(MANPAGE_DIR)
	cargo run generate-man-pages $(MANPAGE_DIR)

check-man:
	man git-br
	man git-remotes

install: man
	@rsync -HUNXLAuprogtv --ignore-errors --fsync --mkpath --progress $(MANPAGE_DIR)/ $(TARGET_MANPATH)/

purge:
	@rm -rf $(MANPAGE_DIR)

format:
	find $(SRC_ROOT) $(TEST_ROOT) -type f -name '*.rs' -exec rustfmt {} \;

cls:
	@printf "\x1b[2J\x1b[3J\x1b[H"

$(TARGET_MANPATH) $(MANPAGE_DIR):
	mkdir -p $@

.PHONY: man purge check-man install env
