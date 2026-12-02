#!/usr/bin/env bash
g++ test.cpp
./a.out
(cd rust && cargo test)
