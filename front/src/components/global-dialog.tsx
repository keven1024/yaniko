import type { ReactNode } from "react"
import { Dialog as DialogPrimitive } from "@base-ui/react/dialog"
import { X } from "lucide-react"
import { Button } from "./ui/button"
import { store, useStore } from "../hooks/useStore"

type CloseType = "resolve" | "reject"

type MyDialogProps = {
  title?: string
  description?: string
  children?: ReactNode
  className?: string
  open?: boolean
  onOpenChange?: (open: boolean) => void
}

export type DialogState = Omit<MyDialogProps, "children" | "open" | "onOpenChange"> & {
  id: string
  render: (props: { hide: (value?: unknown, closeType?: CloseType) => void }) => ReactNode
  resolve: (value?: unknown) => void
  reject: (reason?: unknown) => void
  defaultCloseType?: CloseType
}

function removeDialog(id: string) {
  store._set(
    "dialog",
    (dialogs: DialogState[]) => dialogs.filter((dialog) => dialog.id !== id),
  )
}

export function GlobalDialog() {
  const dialogs = useStore<DialogState[]>("dialog")

  if (!Array.isArray(dialogs) || dialogs.length === 0) return null

  return dialogs.map((dialog) => {
    const {
      id,
      title,
      description,
      render,
      resolve,
      reject,
      defaultCloseType = "resolve",
      ...rest
    } = dialog

    const close = (
      value?: unknown,
      closeType: CloseType = defaultCloseType,
    ) => {
      const activeDialogs = store._get("dialog") as DialogState[]
      if (!activeDialogs.some((activeDialog) => activeDialog.id === id)) return

      removeDialog(id)
      if (closeType === "resolve") {
        resolve(value)
      } else {
        reject(value ?? new Error("Dialog dismissed"))
      }
    }

    return (
      <MyDialog
        key={id}
        {...rest}
        title={title}
        description={description}
        open
        onOpenChange={(open) => {
          if (!open) close()
        }}
      >
        {render({ hide: close })}
      </MyDialog>
    )
  })
}

export function MyDialog({
  children,
  title,
  description,
  className,
  open = false,
  onOpenChange,
}: MyDialogProps) {
  return (
    <DialogPrimitive.Root open={open} onOpenChange={onOpenChange}>
      <DialogPrimitive.Portal>
        <DialogPrimitive.Backdrop className="fixed inset-0 z-50 bg-black/30 backdrop-blur-sm" />
        <DialogPrimitive.Popup className={`fixed top-1/2 left-1/2 z-50 w-[calc(100%-2rem)] max-w-md -translate-x-1/2 -translate-y-1/2 rounded-2xl border bg-background text-foreground shadow-xl outline-none ${className ?? ""}`}>
            <DialogPrimitive.Close
              render={
                <Button
                  variant="ghost"
                  size="icon-sm"
                  className="absolute top-4 right-4"
                />
              }
            >
              <X />
              <span className="sr-only">Close</span>
            </DialogPrimitive.Close>
          <div className="flex max-h-[min(80vh,40rem)] flex-col">
            <div className="border-b px-6 py-5">
              <DialogPrimitive.Title className="pr-8 text-base font-semibold">
                {title ?? "Dialog"}
              </DialogPrimitive.Title>
              {description && (
                <DialogPrimitive.Description className="mt-1 text-sm text-muted-foreground">
                  {description}
                </DialogPrimitive.Description>
              )}
            </div>
            <div className="flex-1 overflow-y-auto p-6 pt-5">{children}</div>
          </div>
        </DialogPrimitive.Popup>
      </DialogPrimitive.Portal>
    </DialogPrimitive.Root>
  )
}
