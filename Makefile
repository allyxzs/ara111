# ARA 111 — Python Essencial
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara111 demo

serve: build
	./bin/ara111 serve

grafico: build
	./bin/ara111 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test build
	./bin/ara111 grafico /tmp/ara111-grafico-check.svg
	diff assets/grafico.svg /tmp/ara111-grafico-check.svg
	./bin/ara111 demo > /dev/null
	./bin/ara111 corrigir exemplo/respostas.json > /dev/null

clean:
	cargo clean
