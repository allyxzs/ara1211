.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1211 demo
serve: build
	./bin/ara1211 serve
grafico: build
	./bin/ara1211 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1211 grafico /tmp/ara1211-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1211-grafico-check.svg
	./bin/ara1211 demo > /dev/null
	./bin/ara1211 diagnose exemplo/zonas.json > /dev/null
clean:
	cargo clean
