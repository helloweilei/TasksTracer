export const PRESET_MEMBER_ROLES = [
  'Software Engineer',
  'Frontend Engineer',
  'Backend Engineer',
  'Full-Stack Engineer',
  'Client Engineer',
  'UI/UX Designer',
  'QA Engineer',
  'DevOps Engineer',
  'Product Manager',
  'Product Owner',
  'Tech Lead',
  'Project Manager',
  'System Architect',
] as const;

export type PresetMemberRole = (typeof PRESET_MEMBER_ROLES)[number];

export const DEFAULT_MEMBER_ROLE: PresetMemberRole = 'Software Engineer';

export const PRESET_ISSUE_COMPONENTS = [
  'Frontend',
  'Backend',
  'UI/UX',
  'QA',
  'DevOps',
  'Product',
  'BA',
  'Full-Stack',
] as const;

export const PRESET_ISSUE_LABELS = [
  'frontend',
  'backend',
  'feature',
  'enhancement',
  'bug',
  'performance',
  'ui/ux',
  'architecture',
  'refactor',
  'security',
  'testing',
  'docs',
  'ci/cd',
  'a11y',
] as const;
