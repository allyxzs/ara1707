.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1707 demo
serve: build
	./bin/ara1707 serve
grafico: build
	./bin/ara1707 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1707 grafico /tmp/ara1707-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1707-grafico-check.svg
	./bin/ara1707 demo > /dev/null
	./bin/ara1707 analyze exemplo/perfil.json > /dev/null
clean:
	cargo clean
