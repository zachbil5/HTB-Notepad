// Tool names offered when adding other tools' output as evidence (
// docs/features.md#tool-output-as-evidence). Only suggestions: any name Rust's `validate::tool_name` accepts works.
export const EVIDENCE_TOOLS = [
  'dig',
  'gobuster',
  'ffuf',
  'feroxbuster',
  'enum4linux',
  'smbclient',
  'nikto',
  'whatweb',
  'wpscan',
  'curl',
] as const;

