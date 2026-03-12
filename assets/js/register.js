console.log("========WDash Register Script========");

const register_form = document.getElementById("register");

if (register_form == null) {
  console.error("Register form not found, exiting...");
  exit();
}

const passkey_name_field = document.getElementsByName("key_name")[0];

if (passkey_name_field == null) {
  console.error("Required field `key_name` not found, exiting...");
  exit();
}

register_form.onsubmit = (e) => {
  e.preventDefault();
  e.stopPropagation();

  fetch('/passkey/start_register/', {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json'
    },
    body: JSON.stringify({ username: passkey_name_field.value })
  })
    .then(response => response.json())
    .then(credentialCreationOptions => {
      credentialCreationOptions.publicKey.challenge = Uint8Array.fromBase64(credentialCreationOptions.publicKey.challenge, { alphabet: 'base64url' });
      credentialCreationOptions.publicKey.user.id = Uint8Array.fromBase64(credentialCreationOptions.publicKey.user.id, { alphabet: 'base64url' });
      credentialCreationOptions.publicKey.excludeCredentials?.forEach(function(listItem) {
        listItem.id = Uint8Array.fromBase64(listItem.id, { alphabet: 'base64url' })
      });

      return navigator.credentials.create({
        publicKey: credentialCreationOptions.publicKey
      });
    })
    .then((credential) => {
      fetch('/passkey/finish_register/', {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json'
        },
        body: JSON.stringify({
          username: passkey_name_field.value,
          credential: {
            id: credential.id,
            rawId: (new Uint8Array(credential.rawId)).toBase64({ alphabet: 'base64url' }),
            type: credential.type,
            response: {
              attestationObject: (new Uint8Array(credential.response.attestationObject)).toBase64({ alphabet: 'base64url' }),
              clientDataJSON: (new Uint8Array(credential.response.clientDataJSON)).toBase64({ alphabet: 'base64url' }),
            },
          }
        })
      })
        .then((response) => {
          const flash_message = document.getElementById('flash_message');
          flash_message.classList.remove("hidden");
          if (response.ok) {
            flash_message.innerHTML = "Successfully registered!";
            window.location.href = "/login";
          } else {
            flash_message.innerHTML = "Error whilst registering!";
          }
        });
    })
}
