FactoryBot.define do
  factory :exhibit do
    library
    name { "Brand" }
    primary_color { "#112233" }
  end

  factory :lending_hold, class: "Lending::Hold" do
    library
    text { "best distributor for startups" }
  end

  factory :publisher_partner, class: "Partners::Publisher" do
    library
  end

  factory :distributor_partner, class: "Partners::Distributor" do
    library
  end
end
