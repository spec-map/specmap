module QuoteDesk
  def self.quote(tier) = RateCard.price(10, tier)
end
