// Tool names offered when adding other tools' output as evidence (DESIGN
// §5.17). Only suggestions: any name Rust's `validate::tool_name` accepts works.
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

