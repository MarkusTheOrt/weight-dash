


const delete_dialog = document.getElementById("delete-entry");

if (delete_dialog == null) {
  throw new Error("Delete dialog not found!");
}

const delete_buttons = document.querySelectorAll("[data-action=delete]");
for (const button of delete_buttons) {
  button.onclick = () => {
    let preview_text = button.getAttribute("data-preview");
    let item_to_delete = button.getAttribute("data-id");
    let preview_elem = delete_dialog.querySelector("span.date");
    let confirm_btn = delete_dialog.querySelector("#confirm-deletion");
    let cancel_btn = delete_dialog.querySelector("#cancel-deletion")
    if (preview_text == null
      || item_to_delete == null
      || preview_elem == null
      || confirm_btn == null
      || cancel_btn == null) {
      console.error("Dialog setup invalid.");
      return;
    }
    delete_dialog.showModal();
    cancel_btn.onclick = () => delete_dialog.close();
    confirm_btn.onclick = () => delete_entry(delete_dialog, item_to_delete);
    delete_dialog.onclick = (e) => close_dialog_on_backdrop.bind(delete_dialog)(e, [confirm_btn, cancel_btn]);


    preview_elem.innerHTML = preview_text;

  }
}

function close_dialog_on_backdrop(e, items_to_unbind) {
  if (e.target === this) {
    this.close();
    this.onclick = null;
    for (const item of items_to_unbind) {
      item.onclick = null;
    }
  }
}

function delete_entry(dialog, id) {
  fetch(`/entries/${id}`, {
    method: "DELETE"
  }).then((res) => {
    if (res.ok) {
      dialog.close();
      location.reload();
    }
  })

}
