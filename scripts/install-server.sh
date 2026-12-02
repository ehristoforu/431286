#!/usr/bin/env bash
# netless PUSH installer - Ubuntu 22.04 LTS
# Installs a self-hosted relay for the Netless research toolkit.
set -euo pipefail
if [[ $EUID -ne 0 ]]; then echo "run as root" >&2; exit 1; fi
if ! grep -q '22.04' /etc/os-release; then echo "Ubuntu 22.04 expected" >&2; exit 1; fi

install -d -m 0750 /etc/netless /var/lib/netless
if [[ ! -f /etc/netless/users.conf ]]; then
  install -m 0600 /dev/null /etc/netless/users.conf
fi
cat >/etc/systemd/system/netless.service <<'UNIT'
[Unit]
Description=Netless research relay
After=network-online.target
Wants=network-online.target
[Service]
Type=simple
User=netless
Group=netless
ExecStart=/usr/local/bin/netless-server --config /etc/netless/server.toml --users /etc/netless/users.conf
Restart=on-failure
RestartSec=3
NoNewPrivileges=true
PrivateTmp=true
ProtectSystem=strict
ProtectHome=true
ReadWritePaths=/var/lib/netless
[Install]
WantedBy=multi-user.target
UNIT
id -u netless >/dev/null 2>&1 || useradd --system --no-create-home --shell /usr/sbin/nologin netless
systemctl daemon-reload
systemctl enable --now netless.service
echo "netless relay installed"
