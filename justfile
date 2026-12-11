run:
    cargo build && cargo run
stress-test-create:
    oha -z 10s -c 100 -m POST \
    -H "Content-Type: application/json" \
    -d '{"name": "test123"}' \
    http://127.0.0.1:8080/db
stress-test-read:
	oha -z 10s -c 100 -m GET --rand-regex-url 'http://127.0.0.1:8080/db/[1-9][0-9]{0,4}'
