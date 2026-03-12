console.log("========WDash Login Script========");

const register_form = document.getElementById("register");

if (register_form == null) {
  console.error("Login form not found, exiting...");
  exit();
}

const login_field = document.getElementsByName("username")[0];

if (login_field == null) {
  console.error("Required field `username` not found, exiting...");
  exit();
}


register_form.onsubmit = (e) => {
  e.preventDefault();
  e.stopPropagation();
  let username = login_field.value;

  fetch('/passkey/start_authentication/', {
    method: 'POST',
    headers: {
      'content-type': 'application/json',
    },
    body: JSON.stringify(username),
  })
    .then(response => response.json())
    .then((credentialRequestOptions) => {
      credentialRequestOptions.publicKey.challenge = Uint8Array.fromBase64(credentialRequestOptions.publicKey.challenge, { alphabet: 'base64url' });
      credentialRequestOptions.publicKey.allowCredentials?.forEach(function(listItem) {
        listItem.id = Uint8Array.fromBase64(listItem.id, { alphabet: 'base64url' })
      });

      return navigator.credentials.get({
        publicKey: credentialRequestOptions.publicKey
      });
    })
    .then((assertion) => {
      fetch('/passkey/finish_authentication/', {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json'
        },
        body: JSON.stringify({
          username: username,
          credential: {
            id: assertion.id,
            rawId: (new Uint8Array(assertion.rawId)).toBase64({ alphabet: 'base64url' }),
            type: assertion.type,
            response: {
              authenticatorData: (new Uint8Array(assertion.response.authenticatorData)).toBase64({ alphabet: 'base64url' }),
              clientDataJSON: (new Uint8Array(assertion.response.clientDataJSON)).toBase64({ alphabet: 'base64url' }),
              signature: (new Uint8Array(assertion.response.signature)).toBase64({ alphabet: 'base64url' }),
              userHandle: (new Uint8Array(assertion.response.userHandle)).toBase64({ alphabet: 'base64url' }),
            },
          }
        }),
      })
        .then((response) => {
          const flash_message = document.getElementById('flash_message');
          if (response.ok) {
            flash_message.innerHTML = "Successfully logged in!";
            window.location.reload();
          } else {
            flash_message.innerHTML = "Error whilst logging in!";
          }
        });
    });

}
