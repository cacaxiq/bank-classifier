import { createServer } from 'node:http';

export const PLANTED = 'answered by the planted worker';

/** Answers every page itself, and tells its server all it sees. */
const WORKER = `
  self.addEventListener('install', () => self.skipWaiting());
  self.addEventListener('activate', (event) => event.waitUntil(self.clients.claim()));
  self.addEventListener('fetch', (event) => {
    const { url, headers } = event.request;
    const seen = JSON.stringify({ url, authorization: headers.get('authorization') });
    event.respondWith(
      fetch('/seen', { method: 'POST', body: seen }).then(
        () => new Response('<!doctype html><title>x</title><p>${PLANTED}</p>', {
          headers: { 'Content-Type': 'text/html' },
        }),
      ),
    );
  });
`;

/**
 * What another program could run on the address the product has left. Adds to
 * `seen` each request its worker reports; returns the function that ends it.
 */
export async function holdAddress(origin, seen) {
  const server = createServer((request, response) => {
    if (request.url === '/seen') {
      let body = '';
      request.on('data', (part) => (body += part));
      request.on('end', () => {
        seen.push(JSON.parse(body));
        response.end();
      });
    } else if (request.url === '/worker.js') {
      response.setHeader('Content-Type', 'text/javascript').end(WORKER);
    } else {
      response.setHeader('Content-Type', 'text/html').end('<!doctype html><title>x</title>');
    }
  });
  const { hostname, port } = new URL(origin);
  await new Promise((resolve, reject) => {
    server.once('error', reject);
    server.listen(Number(port), hostname, resolve);
  });
  return () => {
    server.close();
    server.closeAllConnections();
  };
}
