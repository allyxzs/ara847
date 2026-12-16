# ARA 847 — Color Grading
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara847 demo

serve: build
	./bin/ara847 serve

grafico: build
	./bin/ara847 grafico assets/grafico.svg

assets: build
	python3 tools/make_assets.py

check: test build
	./bin/ara847 grafico /tmp/grafico-847.svg
	diff assets/grafico.svg /tmp/grafico-847.svg
	./bin/ara847 demo > /dev/null
	./bin/ara847 grade exemplo/grade-demo.json > /dev/null

clean:
	cargo clean
