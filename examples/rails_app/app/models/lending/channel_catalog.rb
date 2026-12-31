module Lending
  class ChannelCatalog
    CODING_PLATFORM_NAMES = HoldChannel::BULK_KEYS.map { |key| key.tr("_", " ") }.freeze
  end
end
