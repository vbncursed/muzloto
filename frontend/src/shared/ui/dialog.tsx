import { createPortal } from "react-dom";
import { useLayoutEffect, useRef, type ReactNode } from "react";
import styles from "./dialog.module.css";

export function Dialog({
  title,
  children,
  onClose,
  busy = false,
}: {
  title: string;
  children: ReactNode;
  onClose: () => void;
  busy?: boolean;
}) {
  const ref = useRef<HTMLDialogElement>(null);
  useLayoutEffect(() => {
    const dialog = ref.current!;
    // A native modal makes everything outside it inert, including live regions.
    const notifications = document.getElementById("notifications")!;
    dialog.append(notifications);
    dialog.showModal();
    return () => {
      document.body.append(notifications);
      dialog.close();
    };
  }, []);
  return createPortal(
    <dialog
      ref={ref}
      className={styles.dialog}
      aria-label={title}
      onCancel={(event) => {
        event.preventDefault();
        if (!busy) onClose();
      }}
    >
      <h2>{title}</h2>
      {children}
    </dialog>,
    document.getElementById("room-dialogs")!,
  );
}
