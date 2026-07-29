package main

import (
	"context"
	"flag"
	"fmt"
	"os"
	"os/signal"
	"syscall"

	go_whatsmeow "go.mau.fi/whatsmeow"
	waE2E "go.mau.fi/whatsmeow/proto/waE2E"
	"go.mau.fi/whatsmeow/store/sqlstore"
	"go.mau.fi/whatsmeow/types"
	"go.mau.fi/whatsmeow/types/events"
	waLog "go.mau.fi/whatsmeow/util/log"

	"google.golang.org/protobuf/proto"

	qrterminal "github.com/mdp/qrterminal/v3"

	_ "github.com/mattn/go-sqlite3"
)

func eventHandler(evt interface{}) {
	switch v := evt.(type) {
	case *events.Message:
		fmt.Println("Received a message:", v.Message.GetConversation())
	}
}

func main() {
	groupJID := flag.String("group", "", "target group JID (e.g. 12345@g.us)")
	text := flag.String("text", "", "text to send")
	quoteID := flag.String("quote-id", "", "stanza ID of message to quote/reply to")
	quoteParticipant := flag.String("quote-participant", "", "participant JID of the quoted message sender (required for group quotes)")
	quotePlaceholder := flag.String("quote-placeholder", "", "override placeholder/preview text shown for the quoted message")
	flag.Parse()

	dbLog := waLog.Stdout("Database", "DEBUG", true)
	ctx := context.Background()
	container, err := sqlstore.New(ctx, "sqlite3", "file:examplestore.db?_foreign_keys=on", dbLog)
	if err != nil {
		fmt.Fprintf(os.Stderr, "failed to open store: %v\n", err)
		os.Exit(1)
	}

	deviceStore, err := container.GetFirstDevice(ctx)
	if err != nil {
		fmt.Fprintf(os.Stderr, "failed to get device: %v\n", err)
		os.Exit(1)
	}

	clientLog := waLog.Stdout("Client", "DEBUG", true)
	client := go_whatsmeow.NewClient(deviceStore, clientLog)
	client.AddEventHandler(eventHandler)

	if client.Store.ID == nil {
		qrChan, _ := client.GetQRChannel(context.Background())
		err = client.Connect()
		if err != nil {
			fmt.Fprintf(os.Stderr, "failed to connect: %v\n", err)
			os.Exit(1)
		}
		for evt := range qrChan {
			if evt.Event == "code" {
				fmt.Println("Rendering QR code, scan with WhatsApp on your phone:")
				qrterminal.GenerateHalfBlock(evt.Code, qrterminal.L, os.Stdout)
			} else {
				fmt.Println("Login event:", evt.Event)
			}
		}
	} else {
		err = client.Connect()
		if err != nil {
			fmt.Fprintf(os.Stderr, "failed to connect: %v\n", err)
			os.Exit(1)
		}
	}

	// If CLI flags specify a message to send, send it now (will send a quoted reply if -quote-id provided)
	if *groupJID != "" && *text != "" {
		to, err := types.ParseJID(*groupJID)
		if err != nil {
			fmt.Fprintf(os.Stderr, "invalid group JID: %v\n", err)
		} else {
			msg := &waE2E.Message{
				ExtendedTextMessage: &waE2E.ExtendedTextMessage{
					Text: proto.String(*text),
				},
			}
			if *quoteID != "" {
				ci := &waE2E.ContextInfo{
					StanzaID:  proto.String(*quoteID),
					RemoteJID: proto.String(to.String()),
				}
				if *quoteParticipant != "" {
					ci.Participant = proto.String(*quoteParticipant)
				}
				if *quotePlaceholder != "" {
					ci.QuotedMessage = &waE2E.Message{
						ExtendedTextMessage: &waE2E.ExtendedTextMessage{
							Text: proto.String(*quotePlaceholder),
						},
					}
				}
				msg.ExtendedTextMessage.ContextInfo = ci
			}
			resp, err := client.SendMessage(context.Background(), to, msg)
			if err != nil {
				fmt.Fprintf(os.Stderr, "failed to send message: %v\n", err)
			} else {
				fmt.Println("Sent message ID:", resp.ID)
			}
		}
	}

	// Wait for interrupt
	c := make(chan os.Signal, 1)
	signal.Notify(c, os.Interrupt, syscall.SIGTERM)
	<-c

	client.Disconnect()
}
