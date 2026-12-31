FactoryBot.define do
  factory :library do
    sequence(:name) { |n| "Library #{n}" }
    plan { "free" }
  end
end
