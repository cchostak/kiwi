.PHONY: setup run build test lint fmt docs clean

export PROTOC ?= $(shell pwd)/protoc_bin/bin/protoc

setup:
	cargo build

run:
	cargo run

build:
	cargo build --release

test:
	cargo test

lint:
	cargo clippy -- -D warnings

fmt:
	cargo fmt

docs:
	cargo doc --open

clean:
	cargo clean

stress:
	docker run --rm -i --network host grafana/k6 run -e API_URL=http://localhost:8000 - < stress_test.js
