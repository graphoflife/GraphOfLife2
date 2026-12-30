// The way from the page World to the page Cousin: the network goes along, so that the world need not be played again.
let held = null;
/** Opens the page for this network of `n` agents. Anybody else who opens the same address gets the same network, because the world is played again there. */
export function hand(address, net) { held = { address, ...net }; location.hash = `#/cousin/${address}/${net.step}`; }
/** The network that belongs to this address, if it was just handed over. */
export function handed(address, step) { const net = held; held = null; return net?.address === address && net.step === step ? net : null; }
