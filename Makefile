.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1515 demo
grafico: build
	./bin/ara1515 grafico assets/grafico.svg
serve: build
	./bin/ara1515 serve
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1515 grafico /tmp/ara1515-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1515-grafico-check.svg
	./bin/ara1515 demo > /dev/null
	./bin/ara1515 plan exemplo/debts.json > /dev/null
clean:
	cargo clean
