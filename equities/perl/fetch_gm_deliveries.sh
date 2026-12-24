#!/bin/zsh
# fetch_gm_deliveries.sh: GM's U.S. deliveries by model, each quarter's PDF
# ("GM-Deliveries-Q3-2026.pdf", the table its sales release links) into
# GM_CACHE (by default ~/optimates/data/gm/cache), found from its
# newsroom's feed (news.json) through each sales newsletter to the release.
# What's there kept. Paced at the newsroom's robots.txt crawl-delay, ten
# seconds. The PDFs are served from pressroom.gm.com (news.gm.com's own
# download path answers 404 to a script).
dest=${GM_CACHE:-$HOME/optimates/data/gm/cache}
mkdir -p $dest
get() { sleep 10; curl -sL -f -A 'Mozilla/5.0' "$1" }
for page in $(get https://news.gm.com/news.json | perl -0ne 'while (/\{[^{}]*"title":"[^"]*(?:[Ss]ales|[Dd]eliver)[^"]*"[^{}]*\}/g) { my $o = $&; print "$1\n" if $o =~ /"link":"([^"]+newsletter-archive[^"]+)"/ }' | sort -u); do
  for release in $(get "https://news.gm.com$page" | grep -oE 'href="[^"]*/[0-9]{4}-gmsales[^"]*\.html"' | sed -E 's/href="//; s/"$//' | sort -u); do
    [[ $release == http* ]] || release=https://news.gm.com$release
    for pdf in $(get "$release" | grep -oE 'href="[^"]*/GM-Deliveries-Q[1-4]-[0-9]{4}\.pdf"' | sed -E 's/href="//; s/"$//; s|^https://[^/]*||' | sort -u); do
      name=${pdf:t}
      [[ -s $dest/$name ]] && continue
      get "https://pressroom.gm.com$pdf" > $dest/$name.part && mv $dest/$name.part $dest/$name && echo "$name" || { rm -f $dest/$name.part; echo "$name failed" }
    done
  done
done
# The quarters the feed doesn't reach: the release page by its pattern,
# <year>/<month>/<MMDD>-gmsales.html, the first five days after the
# quarter (a wrong day is a 404). From 2024's second quarter.
for y in 2024 2025 2026; do
  for q in 1 2 3 4; do
    (( y == 2024 && q < 2 )) && continue
    name=GM-Deliveries-Q$q-$y.pdf
    [[ -s $dest/$name ]] && continue
    (( q == 4 )) && { ry=$((y + 1)); mon=jan; mm=01 } || { ry=$y; mm=$(printf %02d $((3 * q + 1))); mon=$(case $q in 1) echo apr;; 2) echo jul;; 3) echo oct;; esac) }
    (( ry * 100 + 10#$mm > $(date +%Y%m) )) && continue
    for d in 01 02 03 04 05; do
      page=$(get "https://news.gm.com/home.detail.html/Pages/news/us/en/$ry/$mon/$mm$d-gmsales.html") || continue
      pdf=$(print -r -- $page | grep -oE 'href="[^"]*/GM-Deliveries-Q[1-4]-[0-9]{4}\.pdf"' | head -1 | sed -E 's/href="//; s/"$//; s|^https://[^/]*||')
      [[ -n $pdf ]] || continue
      get "https://pressroom.gm.com$pdf" > $dest/${pdf:t}.part && mv $dest/${pdf:t}.part $dest/${pdf:t} && echo "${pdf:t}"
      break
    done
  done
done
