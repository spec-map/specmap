module CatalogFiles
  def self.currency
    YAML.safe_load(File.new(Rails.root.join("config/catalog_currency.yml")).read).fetch("currency")
  end

  def self.region
    YAML.safe_load(open(Rails.root.join("config/catalog_region.yml").to_s, &:read)).fetch("region")
  end
end
