export type Change = { detail: string; title: string };

export type Release = {
  changes: Change[];
  date: string;
  summary: string;
  version: string;
};

export const RELEASES: Release[] = [];
