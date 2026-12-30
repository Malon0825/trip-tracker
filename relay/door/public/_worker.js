// A second address for the relay, <project>.pages.dev, that doesn't show the account's name. Everything goes straight to the relay.
export default { fetch: (req, env) => env.RELAY.fetch(req) };
