// Start-up marks for the cold-start benchmark (DESIGN.md#performance-budgets). They are plain
// performance.mark entries named "startup:<step>", read over CDP; cheap
// enough to leave on. Not here: anything the app itself waits on.

export const startupMark = (step: string) => void performance.mark(`startup:${step}`);
