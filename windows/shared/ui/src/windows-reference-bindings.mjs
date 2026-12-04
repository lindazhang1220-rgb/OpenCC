// Released CPU profiles with the same model assets and reference recipes.
// Match both release hashes and keep the recipe checks in the reference catalogue.
const bindings = [
  {
    model: 'large-v3',
    current: ['da7dc42e5093e13852f4cd0724d7e80d85a3afb56ecbb5945c4d5ba0e444f4ea', '6dce3fe7a7f5c94ef14e387a4afbc670b32b929bed333f2ec440ab7b50b78f36', '0dbc4e57d22ff6575f8513994b031e28599da084c3d3a5a67468463ad1477a47'],
    previous: ['da7dc42e5093e13852f4cd0724d7e80d85a3afb56ecbb5945c4d5ba0e444f4ea', '27c7ef6494437dc257d49942d79123b660d3ddba8752a6d04788a1a5942a51cb', '5651446e8b2eaaa31c4f013b61dd6e0555021c81495506bd2cb9e8cdaad2a0df']
  },
  {
    model: 'large-v3-turbo',
    current: ['finite-compare20-v2-d4d138815e8eb3a5813a84dd85020d53bc4ed530fd3870e36dc9aa0075138361', '1ef54af4d0a95af94c8d09952bfed755326041d42f476983016a75cd9fab0749', '518e4545ed9f0a37a48d0af3679c009122d7cf33081b89b8bc8fb51e24eec6e9'],
    previous: ['finite-compare20-v2-d4d138815e8eb3a5813a84dd85020d53bc4ed530fd3870e36dc9aa0075138361', 'd4d138815e8eb3a5813a84dd85020d53bc4ed530fd3870e36dc9aa0075138361', '6925c676a3557d83e6288b93969a5e45d805395e57d54c0bb657ea07c3b685ef']
  },
  {
    model: 'parakeet',
    current: ['finite-parakeet-own-clock111-dc5b924ae6f4489e4966a8aaf401a608ce8b5f051f03ce94e309167109ee3865', '895fa550000d2bd7a51fc522ba71a9d4c01e22dd14a6d7a14130e457ec60bc81', '82c939d0aa349cc282f6f66c9914ca91cf53388b11bcb0ccd6e449e087dfdd1d'],
    previous: ['finite-parakeet-own-clock111-b573fb2db448551a73404fe094b1a923fc3846812f07e0eb170d14dc78434440', '895fa550000d2bd7a51fc522ba71a9d4c01e22dd14a6d7a14130e457ec60bc81', '15e52468e2437c22892266d67e2156f5295bcf4774da07bda22fca687e21078a']
  },
  {
    task: 'mt',
    model: 'index9b',
    current: ['index9b-q4k-vnni-c4a19b8290c0a009fa89d6b7ea9e27be1ffe5d4d203fe0a8f6eab3e42d77424e', '11aeeadd664887b65bc33f609451d1140b47e35712d2589534c29abbf9fd099e', 'af64eee8e46272b0c9b50d4d7a73617eb1799fc0426e192f3ba1d000efc77361'],
    previous: ['finite-mt-app1-original-11aeeadd664887b65bc33f609451d1140b47e35712d2589534c29abbf9fd099e', '11aeeadd664887b65bc33f609451d1140b47e35712d2589534c29abbf9fd099e', '63b875d4dad45688ad261732dd29a46916b997c4620423737f28221014b3d670']
  }
];

export function previousWindowsReferenceIdentity(profile) {
  if (profile.platform !== 'windows-x86_64' || profile.backend !== 'cpu') return undefined;
  const binding = bindings.find(({ task = 'asr', model, current: [revision, library, manifest] }) =>
    profile.task === task && profile.model_id === model && profile.accepted_revision === revision &&
    profile.library_sha256 === library && profile.sdk_manifest_sha256 === manifest);
  if (!binding) return undefined;
  const [accepted_revision, library_sha256, sdk_manifest_sha256] = binding.previous;
  return { ...profile, accepted_revision, library_sha256, sdk_manifest_sha256 };
}
