#!/bin/sh
set -e

# If the SSR server stops, pages fall back to client-side rendering until the container restarts.
node bootstrap/ssr/app.js &

# One container serves the site, so it migrates before it starts taking requests.
./gpadaka migrate --force

# Wait up to 10 seconds for the SSR server, so the first visitors already get server-rendered pages.
node -e "
const deadline = Date.now() + 10000;
const check = () => fetch('http://127.0.0.1:13714/health').then(
    (response) => process.exit(response.ok ? 0 : 1),
    () => (Date.now() < deadline ? setTimeout(check, 200) : process.exit(1)),
);
check();
" || echo 'SSR server is not up yet; pages render on the client until it is.'

exec ./gpadaka
