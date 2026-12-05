/** The pieces of a bug report, as the user left them after reviewing them. */
export type BugReport = {
  title: string;
  description: string;
  steps: string;
  environment: string;
  /** Log lines, oldest first; empty when the user did not tick "include the log". */
  log: string[];
};

/** The repository's new-issue page; `shell.rs` only lets this prefix (and Windows Settings) open. */
const ISSUE_URL = "https://github.com/halilxdev/WindDock/issues/new?";

/** Browsers and GitHub cope with long URLs, but not unlimited ones: stay well under 8 KB. */
const MAX_URL_LENGTH = 7000;

/** The issue body, in English like `.github/ISSUE_TEMPLATE/bug_report.md` (it is for the
 * maintainer, not shown as interface text). */
export function issueBody(report: BugReport): string {
  const sections = [
    `### Description\n\n${report.description.trim()}`,
    `### Steps to reproduce\n\n${report.steps.trim()}`,
    `### Environment\n\n${report.environment.trim()}`,
  ];
  if (report.log.length > 0) {
    sections.push(`### Recent log\n\n\`\`\`text\n${report.log.join("\n")}\n\`\`\``);
  }
  return `${sections.join("\n\n")}\n`;
}

function issueUrl(report: BugReport): string {
  const query = `title=${encodeURIComponent(report.title.trim())}&body=${encodeURIComponent(issueBody(report))}`;
  return ISSUE_URL + query;
}

/** The pre-filled issue URL, kept under the length limit: the oldest log lines go first, then
 * the end of the description. `trimmed` tells the caller something was cut. */
export function buildIssueUrl(report: BugReport): { url: string; trimmed: boolean } {
  let current = report;
  let trimmed = false;
  let url = issueUrl(current);
  while (url.length > MAX_URL_LENGTH) {
    trimmed = true;
    if (current.log.length > 0) {
      current = { ...current, log: current.log.slice(1) };
    } else if (current.steps.length > 0) {
      current = { ...current, steps: current.steps.slice(0, Math.floor(current.steps.length * 0.8)) };
    } else if (current.description.length > 0) {
      current = { ...current, description: current.description.slice(0, Math.floor(current.description.length * 0.8)) };
    } else if (current.environment.length > 0) {
      current = { ...current, environment: current.environment.slice(0, Math.floor(current.environment.length * 0.8)) };
    } else {
      // Only the title is left (the field caps it, so this should not happen).
      current = { ...current, title: current.title.slice(0, Math.floor(current.title.length * 0.8)) };
    }
    url = issueUrl(current);
  }
  return { url, trimmed };
}
