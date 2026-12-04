import { Fragment } from "react";
import { useBarContext } from "./useBarContext";
import { useContentWidth } from "./useContentWidth";
import { useDockVisible } from "./useDockVisible";
import { useWindows } from "./useWindows";
import { AppsList } from "./AppsList";
import { Clock } from "./Clock";
import { ConfigIssueButton, StartSection, SystemSection } from "./sections";
import { useConfigIssues } from "../useConfigIssues";
import type { BarContext, BarElement, WindowInfo } from "../types";
import styles from "./Bar.module.css";

function renderElement(element: BarElement, context: BarContext, windows: WindowInfo[]) {
  const compact = context.orientation === "portrait";
  switch (element) {
    case "start":
      return <StartSection />;
    case "clock":
      return <Clock compact={compact} />;
    case "windows":
      return <AppsList context={context} windows={windows} />;
    case "system":
      return <SystemSection />;
    default:
      return <div className={styles.slot} data-element={element} />;
  }
}

/** The dock of one monitor: its sections, split by discreet vertical lines. */
export function Bar() {
  const context = useBarContext();
  const windows = useWindows();
  const barRef = useContentWidth<HTMLDivElement>();
  const issues = useConfigIssues();
  const visible = useDockVisible(context?.auto_hide);

  return (
    <div
      ref={barRef}
      className={styles.bar}
      data-orientation={context?.orientation}
      data-position={context?.position}
      data-hidden={!visible || undefined}
    >
      {context?.elements.map((element, index) => (
        <Fragment key={element}>
          {index > 0 && <div className={styles.separator} />}
          {context && renderElement(element, context, windows)}
        </Fragment>
      ))}
      {issues.length > 0 && (
        <>
          <div className={styles.separator} />
          <ConfigIssueButton />
        </>
      )}
    </div>
  );
}
