# WhatsApp E2EE Group Messaging PoC Client

A proof-of-concept client built on a modified fork of [whatsmeow](https://github.com/tulir/whatsmeow), developed to investigate group-messaging edge cases in WhatsApp's end-to-end encryption (Signal Protocol / Sender Keys).

## Prerequisites

- Go 1.25+
- A WhatsApp account you control, used as the sending device
- The modified `whatsmeow` library (included as a local module via `replace` in `go.mod`)

## Setup & Login

```bash
go build
go run .
```

On first run, a QR code is printed to the terminal. Scan it with WhatsApp on your phone (**Linked Devices → Link a Device**) to authenticate. Session data is stored locally in `examplestore.db`, so subsequent runs won't require a new QR scan.

## Finding Group IDs and Contact JIDs

The client needs a WhatsApp JID (either a group ID like `12012345678910@g.us` or a phone-number JID like `12345678910@s.whatsapp.net`) as the target address.

**To find these IDs:**

1. Set the client log level to `DEBUG` (in `main.go`: `waLog.Stdout("Client", "DEBUG", false)`).
2. Run the client and let it connect.
3. Either send a message to the target group/contact from your phone, receive a message from them or search for it in the examplestore.db.
4. Copy the relevant ID and use it as the "address" when prompted by the client.


## Usage

Once connected, you'll be prompted for a target address (group or user JID). The main menu offers:

1. **Send message** – sends according to the currently selected attack mode
2. **Set address** – change the target group/user
3. **Edit message content for group members** – override the message content sent to individual devices (used by attack modes that support per-recipient content)
4. **Select attack mode** – see below
5. **Remove member from receiving messages** – exclude a specific device from receiving the (real) message content
6. **Exit**
### Attack Modes

| Mode | Description |
|---|---|
| **None** | Baseline — sends a normal, unmodified group message. |
| **ByteFlip** | Flips the first byte of the Sender Key ciphertext before sending, causing existing session holders to fail decryption and trigger a retry request. whatsmeow's automatic retry-response mechanism then delivers the (optionally per-recipient customized) content via the correctly re-encrypted message. |
| **NewSKD** | Deletes the locally stored Sender Key for the group before sending, forcing a fresh Sender Key Distribution to be sent to (a chosen subset of) recipients via normal E2EE. |
| **SubsetSenderKey** | Sends a group message while only distributing the new Sender Key to a subset of members (respecting removed/excluded members), rather than the full participant list. |

Excluded members (via menu option 5) will not receive a valid decryptable message in any mode
