#!/bin/sh
# Self-signed certificate for staging only — never for production.
#
#   deploy/staging/gen-self-signed.sh pay.staging.example.test /path/to/out
#
# Writes fullchain.pem, privkey.pem (mode 0600) and staging-ca.pem into the
# output directory. Paths match deploy/nginx/paymux.example.com.conf, which
# expects ssl_certificate / ssl_certificate_key. Import staging-ca.pem into the
# test devices' trust stores (or use --insecure) so the browser accepts it.
set -eu

host=${1:-pay.staging.example.test}
out=${2:-.}

mkdir -p "$out"
umask 077

# One self-signed certificate that is both leaf and CA: it carries the staging
# host name in its SAN, so TLS clients that check the name accept it once the
# CA is trusted.
openssl req -x509 -newkey rsa:2048 -sha256 -nodes -days 825 \
	-keyout "$out/privkey.pem" -out "$out/fullchain.pem" \
	-subj "/CN=$host" \
	-addext "subjectAltName=DNS:$host,DNS:localhost,IP:127.0.0.1" \
	-addext "basicConstraints=critical,CA:TRUE" \
	-addext "keyUsage=critical,digitalSignature,keyEncipherment,keyCertSign" \
	-addext "extendedKeyUsage=serverAuth" 2>/dev/null

chmod 600 "$out/privkey.pem"
cp "$out/fullchain.pem" "$out/staging-ca.pem"
chmod 644 "$out/fullchain.pem" "$out/staging-ca.pem"

echo "wrote $out/fullchain.pem $out/privkey.pem $out/staging-ca.pem for $host"
openssl x509 -in "$out/fullchain.pem" -noout -subject -dates -ext subjectAltName
