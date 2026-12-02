CXX ?= g++
CXXFLAGS ?= -std=c++17 -O2 -Wall -Wextra -Werror -Iinclude
BUILD ?= build

LIB := $(BUILD)/libnetless_native.a
TEST := $(BUILD)/netless_native_test

.PHONY: all test clean

all: $(LIB)

$(BUILD):
	mkdir -p $(BUILD)

$(BUILD)/fragment.o: src/fragment.cpp include/netless/fragment.hpp | $(BUILD)
	$(CXX) $(CXXFLAGS) -c $< -o $@

$(LIB): $(BUILD)/fragment.o
	ar rcs $@ $^

$(TEST): tests/self_test.cpp $(LIB)
	$(CXX) $(CXXFLAGS) $< $(LIB) -o $@

test: $(TEST)
	./$(TEST)

clean:
	rm -rf $(BUILD)
