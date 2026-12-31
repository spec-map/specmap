FactoryBot.define do
  factory :shelf do
    library
    sequence(:name) { |n| "Shelf #{n}" }
  end

  factory :shelf_item do
    shelf
    data { { "keyword" => "seo", "volume" => 10 } }
  end
end
