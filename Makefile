#
#  _                                              _      ___    ___
# | |                                            | |    |__ \  / _ \
# | |_Created _       _ __   _ __    ___    __ _ | |__     ) || (_) |
# | '_ \ | | | |     | '_ \ | '_ \  / _ \  / _` || '_ \   / /  \__, |
# | |_) || |_| |     | | | || | | || (_) || (_| || | | | / /_    / /
# |_.__/  \__, |     |_| |_||_| |_| \___/  \__,_||_| |_||____|  /_/
#          __/ |     on 12/11/2025
#         |___/
#

# === CONFIGURATION ===
NAME        := pbrain-gomoku-ai
CRATE_NAME  := Gomoku
CARGO       := cargo
PROFILE     := --release
BIN_DIR     := target/release

# === VERBOSE SWITCH ===
ifndef V
	SILENT = @
else
	SILENT =
endif

# === COLORS ===
GREEN       := $(shell echo -e "\033[0;32m")
VIOLET      := $(shell echo -e "\033[0;35m")
BLUE        := $(shell echo -e "\033[0;34m")
NC          := $(shell echo -e "\033[0m")

# === RULES ===
all: $(NAME)

$(NAME):
	@echo "$(BLUE)[BUILD] Compiling $(CRATE_NAME) in release mode...$(NC)"
	$(SILENT)$(CARGO) build $(PROFILE)
	@echo "$(BLUE)[INFO] Moving binary to root as $(NAME)...$(NC)"
	$(SILENT)cp $(BIN_DIR)/$(CRATE_NAME) ./$(NAME)
	@echo "$(GREEN)[OK] Build successful. Binary: ./$(NAME)$(NC)"

# === DEBUG RULE (Optional) ===
debug:
	@echo "$(BLUE)[BUILD] Compiling in debug mode...$(NC)"
	$(SILENT)$(CARGO) build
	@echo "$(GREEN)[OK] Debug build complete.$(NC)"

# === TESTS ===
tests_run:
	@echo "$(BLUE)[TEST] Running unit tests...$(NC)"
	$(SILENT)$(CARGO) test
	@echo "$(GREEN)[OK] All tests passed.$(NC)"

# === CLEANING ===
clean:
	@echo "$(VIOLET)[CLEAN] Cleaning cargo target directory...$(NC)"
	$(SILENT)$(CARGO) clean
	@echo "$(GREEN)[OK] Clean complete.$(NC)"

fclean: clean
	@echo "$(VIOLET)[FCLEAN] Removing root binary...$(NC)"
	$(SILENT)rm -f $(NAME)
	@echo "$(GREEN)[OK] Full clean complete.$(NC)"

re: fclean all

.PHONY: all clean fclean re tests_run debug