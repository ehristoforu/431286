package main

// csqtt-client: Android bridge for pkg/csqtt25. It authenticates through a VK
// call link, opens TURN allocations, and pumps raw IP packets between the
// Android VpnService TUN descriptor and the CSQTT server.

import (
	"context"
	"errors"
	"flag"
	"fmt"
	"log"
	"net"
	"net/url"
	"os"
	"os/signal"
	"path"
	"strings"
	"sync"
	"syscall"
	"time"

	"github.com/pion/logging"
	"golang.org/x/sys/unix"

	"github.com/cacggghp/vk-turn-proxy/pkg/csqtt"
	"github.com/cacggghp/vk-turn-proxy/pkg/csqtt25"
	"github.com/cacggghp/vk-turn-proxy/pkg/proxy"
)

func main() {
	linkArg := flag.String("link", "", "csqtt:// link or file containing it")
	vkArg := flag.String("vk", "", "VK call link or hash (default: first hash in the link)")
	workers := flag.Int("workers", 4, "workers 1..100")
	modeName := flag.String("mode", "audio", "audio or video")
	keysName := flag.String("keys", "auto", "auto, wrap or dtls")
	sock := flag.String("sock", "", "unix socket path to receive the TUN fd")
	flag.Parse()

	if *linkArg == "" || *sock == "" {
		log.Fatal("csqtt: -link and -sock are required")
	}
	raw, err := readLink(*linkArg)
	if err != nil {
		log.Fatalf("csqtt: %v", err)
	}
	link, err := csqtt25.DecodeLink(raw)
	if err != nil {
		log.Fatalf("csqtt: link: %v", err)
	}
	peer, err := resolve(link.Host, link.Port)
	if err != nil {
		log.Fatalf("csqtt: %v", err)
	}
	linkID := *vkArg
	if linkID == "" && len(link.Hashes) > 0 {
		linkID = link.Hashes[0]
	}
	if strings.Contains(linkID, "://") {
		if u, err := url.Parse(linkID); err == nil {
			linkID = path.Base(u.Path)
		}
	}
	if linkID == "" {
		log.Fatal("csqtt: no VK call link/hash in the csqtt link; pass -vk")
	}
	mode, err := csqtt25.ParseMode(*modeName)
	if err != nil {
		log.Fatalf("csqtt: %v", err)
	}
	keys, err := csqtt25.ParseKeyMode(*keysName)
	if err != nil {
		log.Fatalf("csqtt: %v", err)
	}

	ctx, cancel := signal.NotifyContext(context.Background(), os.Interrupt, syscall.SIGTERM)
	defer cancel()

	var mu sync.Mutex
	var tun *os.File
	var tunIn, tunOut uint64
	deliver := func(pkt []byte) {
		mu.Lock()
		defer mu.Unlock()
		if tun == nil || len(pkt) == 0 {
			return
		}
		if _, err := tun.Write(pkt); err == nil {
			tunOut++
		}
	}

	dial := func(ctx context.Context, workerID int) (net.PacketConn, net.Addr, func(), error) {
		c, err := proxy.GetVKCreds(linkID, nil, "", "", 0, 0, "", "")
		if err != nil {
			return nil, nil, nil, fmt.Errorf("VK credentials: %w", err)
		}
		relay, err := csqtt.DialRelay(
			csqtt.TURNCredentials{Username: c.Username, Password: c.Password, Address: c.Address},
			peer, "udp", logging.LogLevelError, nil,
		)
		if err != nil {
			return nil, nil, nil, fmt.Errorf("TURN allocation: %w", err)
		}
		return relay.Conn, peer, relay.Close, nil
	}

	client, err := csqtt25.Dial(ctx, csqtt25.ClientConfig{
		Password: link.Password,
		Workers:  *workers,
		Mode:     mode,
		Keys:     keys,
		Deliver:  deliver,
		Dial: dial,
		Logf: func(format string, args ...any) {
			fmt.Fprintf(os.Stderr, "csqtt: "+format+"\n", args...)
		},
	})
	if err != nil {
		log.Fatalf("csqtt: dial: %v", err)
	}
	defer client.Close()

	conf := client.Config()
	ip := conf.TunnelIP
	if ip == "" {
		log.Fatal("csqtt: server returned no tunnel address")
	}
	dns := conf.DNS
	if dns == "" {
		dns = "1.1.1.1"
	}
	fmt.Printf("TUNCONF:%s:%s\n", ip, dns)
	os.Stdout.Sync()

	fd, err := receiveFD(ctx, *sock, 120*time.Second)
	if err != nil {
		log.Fatalf("csqtt: tun fd: %v", err)
	}
	tun = os.NewFile(uintptr(fd), "tun")
	mu.Lock()
	mu.Unlock()
	fmt.Println("READY")

	up := make(chan struct{})
	go func() {
		defer close(up)
		buf := make([]byte, 65536)
		for {
			n, err := tun.Read(buf)
			if err != nil {
				return
			}
			if n <= 0 {
				continue
			}
			if err := client.Send(buf[:n]); err == nil {
				tunIn++
			}
		}
	}()
	<-ctx.Done()
	_ = tun.Close()
	<-up
	log.Printf("csqtt: stopped (tun in=%d out=%d)", tunIn, tunOut)
}

func readLink(value string) (string, error) {
	if strings.HasPrefix(value, "csqtt://") {
		return value, nil
	}
	data, err := os.ReadFile(value)
	if err != nil {
		return "", err
	}
	for _, line := range strings.Split(string(data), "\n") {
		if line = strings.TrimSpace(line); strings.HasPrefix(line, "csqtt://") {
			return line, nil
		}
	}
	return "", errors.New("no csqtt:// link")
}

func resolve(host string, port int) (*net.UDPAddr, error) {
	ips, err := net.LookupIP(host)
	if err != nil {
		return nil, err
	}
	for _, ip := range ips {
		if v4 := ip.To4(); v4 != nil {
			return &net.UDPAddr{IP: v4, Port: port}, nil
		}
	}
	return nil, errors.New("host has no IPv4 address")
}

func receiveFD(ctx context.Context, sock string, timeout time.Duration) (int, error) {
	_ = os.Remove(sock)
	addr := &net.UnixAddr{Name: sock, Net: "unix"}
	l, err := net.ListenUnix("unix", addr)
	if err != nil {
		return -1, err
	}
	defer l.Close()
	_ = os.Chmod(sock, 0600)
	_ = l.SetDeadline(time.Now().Add(timeout))
	type result struct {
		fd  int
		err error
	}
	out := make(chan result, 1)
	go func() {
		raw, err := l.File()
		if err != nil {
			out <- result{-1, err}
			return
		}
		defer raw.Close()
		buf := make([]byte, 64)
		oob := make([]byte, unix.CmsgSpace(4))
		_, oobn, _, _, err := unix.Recvmsg(int(raw.Fd()), buf, oob, 0)
		if err != nil {
			out <- result{-1, err}
			return
		}
		msgs, err := unix.ParseSocketControlMessage(oob[:oobn])
		if err != nil || len(msgs) == 0 {
			out <- result{-1, errors.New("no SCM_RIGHTS message")}
			return
		}
		fds, err := unix.ParseUnixRights(&msgs[0])
		if err != nil || len(fds) == 0 {
			out <- result{-1, errors.New("no fd in SCM_RIGHTS")}
			return
		}
		out <- result{fds[0], nil}
	}()
	select {
	case <-ctx.Done():
		return -1, ctx.Err()
	case r := <-out:
		return r.fd, r.err
	}
}

