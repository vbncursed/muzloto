import { useState } from "react";
import { QRCodeSVG } from "qrcode.react";
import { inviteUrl } from "@/entities/room";
import { Dialog } from "@/shared/ui/dialog";
import styles from "./qr-dialog.module.css";

export function InvitePlayer({ code }: { code: string }) {
  const [open, setOpen] = useState(false);
  const local = /^(localhost|127\..*|0\.0\.0\.0|\[::1\])$/.test(location.hostname);
  return (
    <>
      <button onClick={() => setOpen(true)}>QR-код</button>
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
          <button onClick={() => setOpen(false)}>Закрыть</button>
        </Dialog>
      )}
    </>
  );
}
