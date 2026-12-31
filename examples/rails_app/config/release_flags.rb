module ReleaseFlags
  VALUES = [
    WEEKLY_DIGEST_V2 = :weekly_digest_v2,
    BULK_INVITES = :bulk_invites,
  ].freeze

  DESCRIPTIONS = {
    WEEKLY_DIGEST_V2 => "New weekly digest layout",
    BULK_INVITES => "Invite many members at once",
  }.freeze
end
