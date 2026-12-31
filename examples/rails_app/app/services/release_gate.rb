class ReleaseGate
  def self.weekly_digest_v2?(enabled_flags) = enabled_flags.include?(ReleaseFlags::WEEKLY_DIGEST_V2)

  def self.bulk_invites?(enabled_flags) = enabled_flags.include?(:bulk_invites)
end
