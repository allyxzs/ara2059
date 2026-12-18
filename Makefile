.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara2059 demo
serve: build
	./bin/ara2059 serve
grafico: build
	./bin/ara2059 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara2059 grafico /tmp/ara2059-grafico-check.svg
	diff assets/grafico.svg /tmp/ara2059-grafico-check.svg
	./bin/ara2059 demo > /dev/null
	./bin/ara2059 plan exemplo/cenarios.json > /dev/null
clean:
	cargo clean
