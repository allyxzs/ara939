# ARA 939 — Auditoria de Agentes
.PHONY: build test demo grafico serve assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara939 demo

grafico: build
	./bin/ara939 grafico assets/grafico.svg

serve: build
	./bin/ara939 serve

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara939 grafico /tmp/grafico-939.svg
	diff assets/grafico.svg /tmp/grafico-939.svg
	./bin/ara939 auditar exemplo/decisoes.json > /dev/null
	./bin/ara939 explicar 4 > /dev/null

clean:
	cargo clean
