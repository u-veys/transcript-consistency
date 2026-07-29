Sample whatsmeow client

Build and run (macOS / Linux):

1. Ensure CGO is enabled and you have a SQLite driver installed (the example uses github.com/mattn/go-sqlite3).

2. From the `whatsmeow` directory:

```bash
go build ./examples/sample-client
./sample-client
```

The first run will create `examplestore.db` and print a QR code string to pair a phone. Render it with a terminal QR tool (e.g. `qrencode -t ansiutf8`) or a QR-terminal library.

Quoting and placeholder override

You can send a quoted reply and optionally override the preview/placeholder text shown in the quoted bubble:

```bash
go run ./examples/sample-client -group 12345@g.us -text "Reply text" -quote-id <stanza-id> -quote-participant 19876543210@s.whatsapp.net -quote-placeholder "Custom preview text"
```

`-quote-id` should be the stanza/message id you want to reference (see event handlers: `evt.Info.ID`).

`-quote-participant` can also take IDs like `497593294592992@lid`.

You can also send a quoted message from the command line after pairing:

```bash
# send a simple text message to a group
go run ./examples/sample-client -group 12345@g.us -text "Hello from whatsmeow"

# send a quoted reply (you need the stanza id and participant JID of the message to quote)
go run ./examples/sample-client -group 12345@g.us -text "Replying to that message" -quote-id <stanza-id> -quote-participant 19876543210@s.whatsapp.net
```

./sample-client -group 12@g.us -text "whaat ?" -quote-id 3EB0C651BCDCB3AFCD3AD6 -quote-participant 123...@s.whatsapp.net -quote-placeholder "Custom preview text"
