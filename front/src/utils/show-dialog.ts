import type { DialogState } from "../components/global-dialog"
import { store } from "../hooks/useStore"
import { nanoid } from "nanoid"

const showDialog = (
  state: Omit<DialogState, "resolve" | "reject" | "id">,
) => {
  return new Promise<unknown>((resolve, reject) => {
    store._set("dialog", [
      ...(store._get("dialog") as DialogState[]),
      {
        ...state,
        resolve: (value: unknown) => resolve(value),
        reject,
        id: nanoid(),
      },
    ])
  })
}

export default showDialog
