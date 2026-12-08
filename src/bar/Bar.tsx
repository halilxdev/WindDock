import { Fragment } from "react";
import { useBarContext } from "./useBarContext";
import { useContentWidth } from "./useContentWidth";
import { useDockDrag } from "./useDockDrag";
import { useDockVisible } from "./useDockVisible";
import { useWindows } from "./useWindows";
import { openDockMenu } from "./apps";
import { AppsList } from "./AppsList";
import { Clock } from "./Clock";
import { MediaSection, useMedia } from "./MediaSection";
import { ConfigIssueButton, StartSection, SystemSection } from "./sections";
import { useConfigIssues } from "../useConfigIssues";
import { useUpdateStatus } from "../update/useUpdate";
import { useAdaptiveLook } from "../ui/useAdaptiveLook";
import { useWallpaperRefresh } from "../wallpapers/useWallpaperRefresh";
import { useGlass } from "../ui/useGlass";
import { useLightSweep } from "../ui/useLightSweep";
import { usePointerLight } from "../ui/usePointerLight";
import { UpdateButton } from "./UpdateButton";
import type { BarContext, BarElement, WindowInfo } from "../types";
import styles from "./Bar.module.css";

function renderElement(
  element: BarElement,
  context: BarContext,
  windows: WindowInfo[],
  media: ReturnType<typeof useMedia>,
) {
  const compact = context.orientation === "portrait";
  switch (element) {
    case "start":
      return <StartSection />;
    case "clock":
      return <Clock compact={compact} />;
    case "windows":
      return <AppsList context={context} windows={windows} />;
    case "system":
      return <SystemSection devices={!context.batteries_widget} />;
    case "media":
      return (
        <MediaSection
          compact={compact}
          glow={context.media_glow}
          state={media[0]}
          cover={media[1]}
          refresh={media[2]}
        />
      );
    default:
      return <div className={styles.slot} data-element={element} />;
  }
}

/** The dock of one monitor: its sections, split by discreet vertical lines. */
export function Bar() {
  const context = useBarContext();
  const windows = useWindows();
  const barRef = useContentWidth<HTMLDivElement>();
  usePointerLight(barRef);
  useAdaptiveLook(barRef);
  useWallpaperRefresh(context);
  useLightSweep(barRef);
  useGlass(barRef, context?.auto_hide);
  const issues = useConfigIssues();
  const [update] = useUpdateStatus();
  const visible = useDockVisible(context?.auto_hide);
  const drag = useDockDrag();
  const wantsMedia = context?.elements.includes("media") ?? false;
  const media = useMedia(wantsMedia);
  const elements = context?.elements ?? [];
  // The media player is there only while something plays: it grows in and out of the dock.
  const mediaOpen = media[0]?.available ?? false;

  /** A separator doubles as the grip that slides the dock along the bottom of its monitor. */
  const separator = (key: string) => (
    <div
      key={key}
      className={styles.separator}
      onPointerDown={(event) => {
        if (event.button !== 0) return;
        event.preventDefault();
        drag.start();
      }}
    />
  );

  return (
    <div
      ref={barRef}
      className={styles.bar}
      data-orientation={context?.orientation}
      data-position={context?.position}
      data-hidden={!visible || undefined}
      data-dragging={drag.dragging || undefined}
      onContextMenu={openDockMenu}
    >
      {elements.map((element, index) =>
        element === "media" ? (
          // Its separator is inside, so that both come and go together.
          <div key={element} className={styles.collapse} data-collapsed={!mediaOpen || undefined} inert={!mediaOpen}>
            <div className={styles.collapseInner}>
              {index > 0 && separator(`before-${element}`)}
              {context && renderElement(element, context, windows, media)}
            </div>
          </div>
        ) : (
          <Fragment key={element}>
            {index > 0 && separator(`before-${element}`)}
            {context && renderElement(element, context, windows, media)}
          </Fragment>
        ),
      )}
      {issues.length > 0 && (
        <>
          {separator("before-issues")}
          <ConfigIssueButton />
        </>
      )}
      {update?.available && (
        <>
          {separator("before-update")}
          <UpdateButton version={update.available.version} />
        </>
      )}
    </div>
  );
}
