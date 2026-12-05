import type { MouseEvent } from "react";
import { useTranslation } from "react-i18next";
import { UpdateIcon } from "../update/UpdateDetails";
import { BarButton } from "./BarButton";
import { openPopup } from "./apps";
import styles from "./Bar.module.css";

/** Discreet button, shown only while a new version waits: opens its details in the popup. */
export function UpdateButton({ version }: { version: string }) {
  const { t } = useTranslation();
  const open = (event: MouseEvent<HTMLElement>) => {
    const rect = event.currentTarget.getBoundingClientRect();
    openPopup({ key: "update", kind: "update", anchor_x: rect.left + rect.width / 2, width: 340, height: 330, payload: null });
  };
  return (
    <div className={styles.update}>
      <BarButton label={t("update.button", { version })} onClick={open}>
        <UpdateIcon />
      </BarButton>
    </div>
  );
}
