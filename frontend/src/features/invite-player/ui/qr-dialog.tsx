import { notify } from "@/shared/ui/notifications";
import { copyText } from "@/shared/ui/copy-text";
import { useState } from "react";
import { QRCodeSVG } from "qrcode.react";
import { inviteUrl } from "@/entities/room";
import { Dialog } from "@/shared/ui/dialog";
import styles from "./qr-dialog.module.css";

export function InvitePlayer({ code }: { code: string }) {
  const [open, setOpen] = useState(false);
  const [copy, setCopy] = useState("Скопировать код");
  async function copyCode() {
    try {
      await copyText(code);
      setOpen(false);
      notify("success", "Код скопирован");
    } catch {
      setCopy("Не удалось скопировать");
    }
  }
  const local = /^(localhost|127\..*|0\.0\.0\.0|\[::1\])$/.test(location.hostname);
  return (
    <>
      <button
        onClick={() => {
          setCopy("Скопировать код");
          setOpen(true);
        }}
        aria-haspopup="dialog"
      >
        <svg
          aria-hidden="true"
          width="18"
          height="18"
          viewBox="0 0 20 20"
          fill="none"
          stroke="currentColor"
          strokeWidth="2"
        >
          <path d="M2 2h6v6H2zM12 2h6v6h-6zM2 12h6v6H2zM12 11v4h3v3h4m-2-7v2h2m-8 5h1" />
        </svg>
        Пригласить
      </button>
      {open && (
        <Dialog title="Пригласить в комнату" onClose={() => setOpen(false)}>
          {local ? (
            <div>
              Откройте Музлото по адресу компьютера в локальной сети. Ссылка на localhost не
              откроется на другом устройстве.
            </div>
          ) : (
            <>
              <QRCodeSVG
                className={styles.code}
                title={"Приглашение в комнату " + code}
                value={inviteUrl(location.origin, code)}
                size={280}
                fgColor="#091628"
                marginSize={4}
                level="M"
              />
              <div className={styles.hint}>Наведите камеру телефона на QR-код и введите имя</div>
            </>
          )}
          <button className={styles.copy} onClick={copyCode} aria-live="polite">
            {copy} · {code}
          </button>
          <button onClick={() => setOpen(false)}>Закрыть</button>
        </Dialog>
      )}
    </>
  );
}
