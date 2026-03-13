console.log("========WDash Settings Script========");

const generate_new_key_btn = document.getElementById("gen-new-key");

if (generate_new_key_btn == null) {
  console.error("Generate Key Button not found.");
  exit();
}

generate_new_key_btn.onclick = () => {
  const dialog = document.getElementById("settings");
  if (dialog == null) {
    console.error("Dialog not found");
    return;
  }
  dialog.showModal();
  dialog.onclick = close_dialog_on_backdrop.bind(dialog);
}

function close_dialog_on_backdrop(e) {
  if (e.target === this) {
    this.close();
    this.onclick = null;
  }
}

const new_key_form = document.getElementById("new-key-form");

if (new_key_form == null) {
  console.error("Generate key form not found.");
  exit();
}

new_key_form.onsubmit = (e) => {
  e.preventDefault();
  e.stopPropagation();

  const expiry = document.getElementById("expiry-select");
  if (expiry == null) {
    console.error("Expiry select not found");
    return;
  }

  let expiry_value = +expiry.value;
  if (expiry_value == null) {
    console.error("Cannot extract expiry value.");
    return;
  }
  if (expiry_value == 0) {
    expiry_value = null;
  }

  fetch("/keys", {
    method: "POST",
    headers: {
      'content-type': "application/json",
    },
    body: JSON.stringify({
      expiry: expiry_value
    }),
  }).then((res) => res.json()).then((key) => {
    let dialog = document.getElementById("settings");
    if (dialog == null) return;
    dialog.close();
    let new_key = document.getElementById("new-key");
    let new_key_input = document.getElementById("newly-generated-key");
    let dismiss_btn = document.getElementById("finish-key-gen");
    if (new_key == null || new_key_input == null || dismiss_btn == null) return;
    new_key_input.value = key;
    navigator.clipboard.writeText(key);
    new_key.showModal();
    dismiss_btn.onclick = () => {
      new_key_input.value = "";
      new_key.close();
      location.reload();
    }
  });
}

let deletes = document.querySelectorAll("[data-action=delete-key]");
let remove_dialog = document.getElementById("remove");
let sure_button = document.getElementById("delete-key-sure");
let close_button = document.getElementById("close");

if (remove_dialog == null || sure_button == null) {
  console.error("Remove dialog not found.");
  exit();
}

for (const button of deletes) {
  button.onclick = () => {
    remove_dialog.showModal();
    remove_dialog.onclick = () => { close_dialog_on_backdrop.bind(remove_dialog)(); close_button.onclick = null; sure_button.onclick = null; };
    let key_id = button.getAttribute("data-key-id");
    let key_prefix = button.getAttribute("data-key-prefix");
    let describe = document.getElementById("key-describe");
    if (describe == null || key_id == null || key_prefix == null) return;
    describe.innerHTML = `M&ouml;chten sie den Schl&uuml;ssel <pre>${key_prefix}</pre> l&ouml;schen?`;
    close_button.onclick = () => { remove_dialog.onclick = null; remove_dialog.close(); sure_button.onclick = null; }
    sure_button.onclick = () => { delete_key.bind(sure_button)(key_id, remove_dialog) };
  }
}

function delete_key(id, dialog) {
  sure_button.onclick = null;
  fetch(`/keys/${id}`, {
    method: "DELETE",
  }).then((res) => {
    if (res.ok) {
      dialog.close();
      dialog.onclick = null;
      location.reload();
    }
  })
}

