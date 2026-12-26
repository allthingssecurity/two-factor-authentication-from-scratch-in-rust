const hex = (bytes) => [...new Uint8Array(bytes)]
  .map((b) => b.toString(16).padStart(2, "0")).join("");
const bytes = (hex) => Uint8Array.from(hex.match(/../g), (b) => parseInt(b, 16));

async function send(path, fields) {
  const body = new URLSearchParams(fields);
  return (await fetch(path, { method: "POST", body })).text();
}

async function makePasskey() {
  const key = await navigator.credentials.create({ publicKey: {
    challenge: bytes(await send("/question", {})),
    rp: { name: "Seeds" },
    user: { id: bytes("01"), name: "clara", displayName: "Clara" },
    pubKeyCredParams: [{ type: "public-key", alg: -7 }],
    authenticatorSelection:
      { residentKey: "required", userVerification: "required" },
  } });
  return send("/make", {
    id: hex(key.rawId),
    key: hex(key.response.getPublicKey()),
    note: hex(key.response.clientDataJSON),
    device: hex(key.response.getAuthenticatorData()),
  });
}

async function usePasskey() {
  const key = await navigator.credentials.get({ publicKey: {
    challenge: bytes(await send("/question", {})),
    userVerification: "required",
  } });
  return send("/use", {
    id: hex(key.rawId),
    note: hex(key.response.clientDataJSON),
    device: hex(key.response.authenticatorData),
    signature: hex(key.response.signature),
  });
}

async function show(work) {
  const place = document.getElementById("answer");
  try { place.textContent = await work(); }
  catch (error) { place.textContent = "the browser said no: " + error.name; }
}
