#!/bin/zsh
# [FROM=PATH] fetch_document.sh ID URL PUBLISHER TITLE: archive a source document that
# a hand-kept table cites (src/documents.tsv). The bytes go to
# $DOCUMENTS (default ~/optimates/data/documents) as <sha256>.<ext>, its
# text beside them as <sha256>.txt (HTML: tags stripped, entities decoded;
# PDF: perl/pdftext.swift). Prints the documents.tsv row to add.
#
# Each download lands in a new directory of its own first and is only
# moved, read and hashed there: nothing fetched is ever run. A generic
# User-Agent, nothing of who's asking. Refused (an HTTP error, or HTML
# with no text, as a page that renders only with JavaScript): exits 1 and
# says so, and nothing is archived.
set -eu
(( $# == 4 )) || { echo "usage: fetch_document.sh ID URL PUBLISHER TITLE" >&2; exit 2 }
id=$1 url=$2 publisher=$3 title=$4
here=${0:A:h}
docs=${DOCUMENTS:-$HOME/optimates/data/documents}
mkdir -p $docs
dl=$(mktemp -d)
trap 'rm -rf $dl' EXIT
if [[ -n ${FROM:-} ]]; then
  # FROM=PATH: a copy already fetched (an EDGAR cache's filing, fetched by
  # fetch_filing.sh from URL), archived as is.
  cp $FROM $dl/doc || exit 1
  code="200 $(file -b --mime-type $FROM)"
else
code=$(curl -sSL --compressed --max-time 120 -A 'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.0 Safari/605.1.15' \
  -H 'Accept-Language: en-US,en;q=0.9' -o $dl/doc -w '%{http_code} %{content_type}' "$url") || { echo "$id: curl failed: $url" >&2; exit 1 }
fi
http=${code%% *} type=${code#* }
[[ $http == 2* ]] || { echo "$id: HTTP $http: $url" >&2; exit 1 }
case "$type:$(head -c 5 $dl/doc)" in
  *pdf*|*:%PDF-) ext=pdf ;;
  *spreadsheet*|*excel*|*:PK*) ext=xlsx ;;
  *) ext=html ;;
esac
sha=$(shasum -a 256 $dl/doc | cut -d' ' -f1)
case $ext in
  pdf) swift $here/pdftext.swift $dl/doc > $dl/txt 2>/dev/null || : ;;
  html) perl $here/html_text.pl < $dl/doc > $dl/txt ;;
  *) : > $dl/txt ;;
esac
if [[ $ext != xlsx ]] && (( $(wc -w < $dl/txt) < 50 )); then
  echo "$id: no text ($ext, $(wc -c < $dl/doc) bytes): renders by script or refused: $url" >&2; exit 1
fi
mv $dl/doc $docs/$sha.$ext
mv $dl/txt $docs/$sha.txt
printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\n' $id $url $(date +%F) $sha $ext "$publisher" "$title"
