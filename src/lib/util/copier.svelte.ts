// Copy-to-clipboard with a short "copied" confirmation on the button that
// did it. One copier per component; `is(id)` is reactive in templates.
import { copyText } from './clipboard';
import { COPIED_MS } from '$lib/core/timings';

export function createCopier() {
  let copied = $state<string | null>(null);
  return {
    /** True while the confirmation for `id` is showing. */
    is: (id: string) => copied === id,
    /** Copy (sanitized) text; resolves false if the clipboard refused. */
    async copy(id: string, text: string): Promise<boolean> {
      if (!(await copyText(text))) return false;
      copied = id;
      setTimeout(() => copied === id && (copied = null), COPIED_MS);
      return true;
    },
  };
}
