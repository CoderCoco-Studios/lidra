import semver from 'semver'

class Release extends semver.SemVer {
  /** @returns {string} */
  label() { return `Release ${this.version}` }
}

/**
 * @param {string} text
 * @returns {Release}
 */
export function release(text) { return new Release(text) }
