//! Generated from Pokémon GO masterfile — group "pokemonExtendedSettings" templateIds.

use crate::{AllVariants, AsStr, FromStrEnum};
use serde::{Deserialize, Serialize};

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, AllVariants, AsStr, FromStrEnum,
)]
pub enum PokemonExtendedSettingsTemplateId {
    #[serde(rename = "EXTENDED_V0001_POKEMON_BULBASAUR")]
    ExtendedV0001PokemonBulbasaur,
    #[serde(rename = "EXTENDED_V0001_POKEMON_BULBASAUR_FALL_2019")]
    ExtendedV0001PokemonBulbasaurFall2019,
    #[serde(rename = "EXTENDED_V0001_POKEMON_BULBASAUR_NORMAL")]
    ExtendedV0001PokemonBulbasaurNormal,
    #[serde(rename = "EXTENDED_V0002_POKEMON_IVYSAUR")]
    ExtendedV0002PokemonIvysaur,
    #[serde(rename = "EXTENDED_V0002_POKEMON_IVYSAUR_NORMAL")]
    ExtendedV0002PokemonIvysaurNormal,
    #[serde(rename = "EXTENDED_V0003_POKEMON_VENUSAUR")]
    ExtendedV0003PokemonVenusaur,
    #[serde(rename = "EXTENDED_V0003_POKEMON_VENUSAUR_COPY_2019")]
    ExtendedV0003PokemonVenusaurCopy2019,
    #[serde(rename = "EXTENDED_V0003_POKEMON_VENUSAUR_NORMAL")]
    ExtendedV0003PokemonVenusaurNormal,
    #[serde(rename = "EXTENDED_V0004_POKEMON_CHARMANDER")]
    ExtendedV0004PokemonCharmander,
    #[serde(rename = "EXTENDED_V0004_POKEMON_CHARMANDER_FALL_2019")]
    ExtendedV0004PokemonCharmanderFall2019,
    #[serde(rename = "EXTENDED_V0004_POKEMON_CHARMANDER_GOGGLES_2026")]
    ExtendedV0004PokemonCharmanderGoggles2026,
    #[serde(rename = "EXTENDED_V0004_POKEMON_CHARMANDER_NORMAL")]
    ExtendedV0004PokemonCharmanderNormal,
    #[serde(rename = "EXTENDED_V0005_POKEMON_CHARMELEON")]
    ExtendedV0005PokemonCharmeleon,
    #[serde(rename = "EXTENDED_V0005_POKEMON_CHARMELEON_GOGGLES_2026")]
    ExtendedV0005PokemonCharmeleonGoggles2026,
    #[serde(rename = "EXTENDED_V0005_POKEMON_CHARMELEON_NORMAL")]
    ExtendedV0005PokemonCharmeleonNormal,
    #[serde(rename = "EXTENDED_V0006_POKEMON_CHARIZARD")]
    ExtendedV0006PokemonCharizard,
    #[serde(rename = "EXTENDED_V0006_POKEMON_CHARIZARD_COPY_2019")]
    ExtendedV0006PokemonCharizardCopy2019,
    #[serde(rename = "EXTENDED_V0006_POKEMON_CHARIZARD_GOGGLES_2026")]
    ExtendedV0006PokemonCharizardGoggles2026,
    #[serde(rename = "EXTENDED_V0006_POKEMON_CHARIZARD_NORMAL")]
    ExtendedV0006PokemonCharizardNormal,
    #[serde(rename = "EXTENDED_V0007_POKEMON_SQUIRTLE")]
    ExtendedV0007PokemonSquirtle,
    #[serde(rename = "EXTENDED_V0007_POKEMON_SQUIRTLE_FALL_2019")]
    ExtendedV0007PokemonSquirtleFall2019,
    #[serde(rename = "EXTENDED_V0007_POKEMON_SQUIRTLE_NORMAL")]
    ExtendedV0007PokemonSquirtleNormal,
    #[serde(rename = "EXTENDED_V0008_POKEMON_WARTORTLE")]
    ExtendedV0008PokemonWartortle,
    #[serde(rename = "EXTENDED_V0008_POKEMON_WARTORTLE_NORMAL")]
    ExtendedV0008PokemonWartortleNormal,
    #[serde(rename = "EXTENDED_V0009_POKEMON_BLASTOISE")]
    ExtendedV0009PokemonBlastoise,
    #[serde(rename = "EXTENDED_V0009_POKEMON_BLASTOISE_COPY_2019")]
    ExtendedV0009PokemonBlastoiseCopy2019,
    #[serde(rename = "EXTENDED_V0009_POKEMON_BLASTOISE_NORMAL")]
    ExtendedV0009PokemonBlastoiseNormal,
    #[serde(rename = "EXTENDED_V0010_POKEMON_CATERPIE")]
    ExtendedV0010PokemonCaterpie,
    #[serde(rename = "EXTENDED_V0010_POKEMON_CATERPIE_GOFEST_2026")]
    ExtendedV0010PokemonCaterpieGofest2026,
    #[serde(rename = "EXTENDED_V0010_POKEMON_CATERPIE_NORMAL")]
    ExtendedV0010PokemonCaterpieNormal,
    #[serde(rename = "EXTENDED_V0011_POKEMON_METAPOD")]
    ExtendedV0011PokemonMetapod,
    #[serde(rename = "EXTENDED_V0011_POKEMON_METAPOD_NORMAL")]
    ExtendedV0011PokemonMetapodNormal,
    #[serde(rename = "EXTENDED_V0012_POKEMON_BUTTERFREE")]
    ExtendedV0012PokemonButterfree,
    #[serde(rename = "EXTENDED_V0012_POKEMON_BUTTERFREE_NORMAL")]
    ExtendedV0012PokemonButterfreeNormal,
    #[serde(rename = "EXTENDED_V0013_POKEMON_WEEDLE")]
    ExtendedV0013PokemonWeedle,
    #[serde(rename = "EXTENDED_V0013_POKEMON_WEEDLE_NORMAL")]
    ExtendedV0013PokemonWeedleNormal,
    #[serde(rename = "EXTENDED_V0014_POKEMON_KAKUNA")]
    ExtendedV0014PokemonKakuna,
    #[serde(rename = "EXTENDED_V0014_POKEMON_KAKUNA_NORMAL")]
    ExtendedV0014PokemonKakunaNormal,
    #[serde(rename = "EXTENDED_V0015_POKEMON_BEEDRILL")]
    ExtendedV0015PokemonBeedrill,
    #[serde(rename = "EXTENDED_V0015_POKEMON_BEEDRILL_NORMAL")]
    ExtendedV0015PokemonBeedrillNormal,
    #[serde(rename = "EXTENDED_V0016_POKEMON_PIDGEY")]
    ExtendedV0016PokemonPidgey,
    #[serde(rename = "EXTENDED_V0016_POKEMON_PIDGEY_NORMAL")]
    ExtendedV0016PokemonPidgeyNormal,
    #[serde(rename = "EXTENDED_V0017_POKEMON_PIDGEOTTO")]
    ExtendedV0017PokemonPidgeotto,
    #[serde(rename = "EXTENDED_V0017_POKEMON_PIDGEOTTO_NORMAL")]
    ExtendedV0017PokemonPidgeottoNormal,
    #[serde(rename = "EXTENDED_V0018_POKEMON_PIDGEOT")]
    ExtendedV0018PokemonPidgeot,
    #[serde(rename = "EXTENDED_V0018_POKEMON_PIDGEOT_NORMAL")]
    ExtendedV0018PokemonPidgeotNormal,
    #[serde(rename = "EXTENDED_V0019_POKEMON_RATTATA")]
    ExtendedV0019PokemonRattata,
    #[serde(rename = "EXTENDED_V0019_POKEMON_RATTATA_ALOLA")]
    ExtendedV0019PokemonRattataAlola,
    #[serde(rename = "EXTENDED_V0019_POKEMON_RATTATA_NORMAL")]
    ExtendedV0019PokemonRattataNormal,
    #[serde(rename = "EXTENDED_V0020_POKEMON_RATICATE")]
    ExtendedV0020PokemonRaticate,
    #[serde(rename = "EXTENDED_V0020_POKEMON_RATICATE_ALOLA")]
    ExtendedV0020PokemonRaticateAlola,
    #[serde(rename = "EXTENDED_V0020_POKEMON_RATICATE_NORMAL")]
    ExtendedV0020PokemonRaticateNormal,
    #[serde(rename = "EXTENDED_V0021_POKEMON_SPEAROW")]
    ExtendedV0021PokemonSpearow,
    #[serde(rename = "EXTENDED_V0021_POKEMON_SPEAROW_NORMAL")]
    ExtendedV0021PokemonSpearowNormal,
    #[serde(rename = "EXTENDED_V0022_POKEMON_FEAROW")]
    ExtendedV0022PokemonFearow,
    #[serde(rename = "EXTENDED_V0022_POKEMON_FEAROW_NORMAL")]
    ExtendedV0022PokemonFearowNormal,
    #[serde(rename = "EXTENDED_V0023_POKEMON_EKANS")]
    ExtendedV0023PokemonEkans,
    #[serde(rename = "EXTENDED_V0023_POKEMON_EKANS_NORMAL")]
    ExtendedV0023PokemonEkansNormal,
    #[serde(rename = "EXTENDED_V0024_POKEMON_ARBOK")]
    ExtendedV0024PokemonArbok,
    #[serde(rename = "EXTENDED_V0024_POKEMON_ARBOK_NORMAL")]
    ExtendedV0024PokemonArbokNormal,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU")]
    ExtendedV0025PokemonPikachu,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_ADVENTURE_HAT_2020")]
    ExtendedV0025PokemonPikachuAdventureHat2020,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_ANNIVERSARY_2026")]
    ExtendedV0025PokemonPikachuAnniversary2026,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_ANNIVERSARY_2026_MALAYSIA_01")]
    ExtendedV0025PokemonPikachuAnniversary2026Malaysia01,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_ANNIVERSARY_2026_PHILIPPINE_01")]
    ExtendedV0025PokemonPikachuAnniversary2026Philippine01,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_ANNIVERSARY_2026_SINGAPORE_01")]
    ExtendedV0025PokemonPikachuAnniversary2026Singapore01,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_ANNIVERSARY_2026_TAIWAN_01")]
    ExtendedV0025PokemonPikachuAnniversary2026Taiwan01,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_BB_2026")]
    ExtendedV0025PokemonPikachuBb2026,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_COPY_2019")]
    ExtendedV0025PokemonPikachuCopy2019,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_COSTUME_2020")]
    ExtendedV0025PokemonPikachuCostume2020,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_DIWALI_2024")]
    ExtendedV0025PokemonPikachuDiwali2024,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_DOCTOR")]
    ExtendedV0025PokemonPikachuDoctor,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_FALL_2019")]
    ExtendedV0025PokemonPikachuFall2019,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_FLYING_01")]
    ExtendedV0025PokemonPikachuFlying01,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_FLYING_02")]
    ExtendedV0025PokemonPikachuFlying02,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_FLYING_03")]
    ExtendedV0025PokemonPikachuFlying03,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_FLYING_04")]
    ExtendedV0025PokemonPikachuFlying04,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_FLYING_5TH_ANNIV")]
    ExtendedV0025PokemonPikachuFlying5thAnniv,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_FLYING_OKINAWA")]
    ExtendedV0025PokemonPikachuFlyingOkinawa,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_FOSSIL_2026")]
    ExtendedV0025PokemonPikachuFossil2026,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_GLASS_HELMET_2026")]
    ExtendedV0025PokemonPikachuGlassHelmet2026,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_GOFEST_2022")]
    ExtendedV0025PokemonPikachuGofest2022,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_GOFEST_2024_MTIARA")]
    ExtendedV0025PokemonPikachuGofest2024Mtiara,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_GOFEST_2024_STIARA")]
    ExtendedV0025PokemonPikachuGofest2024Stiara,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_GOFEST_2025_GOGGLES_BLUE")]
    ExtendedV0025PokemonPikachuGofest2025GogglesBlue,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_GOFEST_2025_GOGGLES_RED")]
    ExtendedV0025PokemonPikachuGofest2025GogglesRed,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_GOFEST_2025_GOGGLES_YELLOW")]
    ExtendedV0025PokemonPikachuGofest2025GogglesYellow,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_GOFEST_2025_MONOCLE_BLUE")]
    ExtendedV0025PokemonPikachuGofest2025MonocleBlue,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_GOFEST_2025_MONOCLE_RED")]
    ExtendedV0025PokemonPikachuGofest2025MonocleRed,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_GOFEST_2025_MONOCLE_YELLOW")]
    ExtendedV0025PokemonPikachuGofest2025MonocleYellow,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_GOFEST_2026_CAP_BLUE")]
    ExtendedV0025PokemonPikachuGofest2026CapBlue,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_GOFEST_2026_CAP_RED")]
    ExtendedV0025PokemonPikachuGofest2026CapRed,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_GOFEST_2026_CAP_YELLOW")]
    ExtendedV0025PokemonPikachuGofest2026CapYellow,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_GOTOUR_2024_A")]
    ExtendedV0025PokemonPikachuGotour2024A,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_GOTOUR_2024_A_02")]
    ExtendedV0025PokemonPikachuGotour2024A02,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_GOTOUR_2024_B")]
    ExtendedV0025PokemonPikachuGotour2024B,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_GOTOUR_2024_B_02")]
    ExtendedV0025PokemonPikachuGotour2024B02,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_GOTOUR_2025_A")]
    ExtendedV0025PokemonPikachuGotour2025A,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_GOTOUR_2025_A_02")]
    ExtendedV0025PokemonPikachuGotour2025A02,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_GOTOUR_2025_B")]
    ExtendedV0025PokemonPikachuGotour2025B,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_GOTOUR_2025_B_02")]
    ExtendedV0025PokemonPikachuGotour2025B02,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_GOTOUR_2026_A")]
    ExtendedV0025PokemonPikachuGotour2026A,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_GOTOUR_2026_A_02")]
    ExtendedV0025PokemonPikachuGotour2026A02,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_GOTOUR_2026_B")]
    ExtendedV0025PokemonPikachuGotour2026B,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_GOTOUR_2026_B_02")]
    ExtendedV0025PokemonPikachuGotour2026B02,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_GOTOUR_2026_C")]
    ExtendedV0025PokemonPikachuGotour2026C,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_GOTOUR_2026_C_02")]
    ExtendedV0025PokemonPikachuGotour2026C02,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_GOTOUR_2027_A")]
    ExtendedV0025PokemonPikachuGotour2027A,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_GOTOUR_2027_A_02")]
    ExtendedV0025PokemonPikachuGotour2027A02,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_GOTOUR_2027_B")]
    ExtendedV0025PokemonPikachuGotour2027B,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_GOTOUR_2027_B_02")]
    ExtendedV0025PokemonPikachuGotour2027B02,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_HALLOWEEN_2026")]
    ExtendedV0025PokemonPikachuHalloween2026,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_HORIZONS")]
    ExtendedV0025PokemonPikachuHorizons,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_JEJU")]
    ExtendedV0025PokemonPikachuJeju,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_K_2026_A_01")]
    ExtendedV0025PokemonPikachuK2026A01,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_KARIYUSHI")]
    ExtendedV0025PokemonPikachuKariyushi,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_KURTA")]
    ExtendedV0025PokemonPikachuKurta,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_NORMAL")]
    ExtendedV0025PokemonPikachuNormal,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_POP_STAR")]
    ExtendedV0025PokemonPikachuPopStar,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_PXP_2026")]
    ExtendedV0025PokemonPikachuPxp2026,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_ROCK_STAR")]
    ExtendedV0025PokemonPikachuRockStar,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_SUMMER_2023_A")]
    ExtendedV0025PokemonPikachuSummer2023A,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_SUMMER_2023_B")]
    ExtendedV0025PokemonPikachuSummer2023B,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_SUMMER_2023_C")]
    ExtendedV0025PokemonPikachuSummer2023C,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_SUMMER_2023_D")]
    ExtendedV0025PokemonPikachuSummer2023D,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_SUMMER_2023_E")]
    ExtendedV0025PokemonPikachuSummer2023E,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_TSHIRT_01")]
    ExtendedV0025PokemonPikachuTshirt01,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_TSHIRT_02")]
    ExtendedV0025PokemonPikachuTshirt02,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_TSHIRT_03")]
    ExtendedV0025PokemonPikachuTshirt03,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_VISOR_2026")]
    ExtendedV0025PokemonPikachuVisor2026,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_VS_2019")]
    ExtendedV0025PokemonPikachuVs2019,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_WCS_2022")]
    ExtendedV0025PokemonPikachuWcs2022,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_WCS_2023")]
    ExtendedV0025PokemonPikachuWcs2023,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_WCS_2024")]
    ExtendedV0025PokemonPikachuWcs2024,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_WCS_2025")]
    ExtendedV0025PokemonPikachuWcs2025,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_WCS_2026")]
    ExtendedV0025PokemonPikachuWcs2026,
    #[serde(rename = "EXTENDED_V0025_POKEMON_PIKACHU_WINTER_2020")]
    ExtendedV0025PokemonPikachuWinter2020,
    #[serde(rename = "EXTENDED_V0026_POKEMON_RAICHU")]
    ExtendedV0026PokemonRaichu,
    #[serde(rename = "EXTENDED_V0026_POKEMON_RAICHU_ALOLA")]
    ExtendedV0026PokemonRaichuAlola,
    #[serde(rename = "EXTENDED_V0026_POKEMON_RAICHU_NORMAL")]
    ExtendedV0026PokemonRaichuNormal,
    #[serde(rename = "EXTENDED_V0027_POKEMON_SANDSHREW")]
    ExtendedV0027PokemonSandshrew,
    #[serde(rename = "EXTENDED_V0027_POKEMON_SANDSHREW_ALOLA")]
    ExtendedV0027PokemonSandshrewAlola,
    #[serde(rename = "EXTENDED_V0027_POKEMON_SANDSHREW_NORMAL")]
    ExtendedV0027PokemonSandshrewNormal,
    #[serde(rename = "EXTENDED_V0028_POKEMON_SANDSLASH")]
    ExtendedV0028PokemonSandslash,
    #[serde(rename = "EXTENDED_V0028_POKEMON_SANDSLASH_ALOLA")]
    ExtendedV0028PokemonSandslashAlola,
    #[serde(rename = "EXTENDED_V0028_POKEMON_SANDSLASH_NORMAL")]
    ExtendedV0028PokemonSandslashNormal,
    #[serde(rename = "EXTENDED_V0029_POKEMON_NIDORAN")]
    ExtendedV0029PokemonNidoran,
    #[serde(rename = "EXTENDED_V0029_POKEMON_NIDORAN_NORMAL")]
    ExtendedV0029PokemonNidoranNormal,
    #[serde(rename = "EXTENDED_V0030_POKEMON_NIDORINA")]
    ExtendedV0030PokemonNidorina,
    #[serde(rename = "EXTENDED_V0030_POKEMON_NIDORINA_NORMAL")]
    ExtendedV0030PokemonNidorinaNormal,
    #[serde(rename = "EXTENDED_V0031_POKEMON_NIDOQUEEN")]
    ExtendedV0031PokemonNidoqueen,
    #[serde(rename = "EXTENDED_V0031_POKEMON_NIDOQUEEN_NORMAL")]
    ExtendedV0031PokemonNidoqueenNormal,
    #[serde(rename = "EXTENDED_V0032_POKEMON_NIDORAN")]
    ExtendedV0032PokemonNidoran,
    #[serde(rename = "EXTENDED_V0032_POKEMON_NIDORAN_NORMAL")]
    ExtendedV0032PokemonNidoranNormal,
    #[serde(rename = "EXTENDED_V0033_POKEMON_NIDORINO")]
    ExtendedV0033PokemonNidorino,
    #[serde(rename = "EXTENDED_V0033_POKEMON_NIDORINO_NORMAL")]
    ExtendedV0033PokemonNidorinoNormal,
    #[serde(rename = "EXTENDED_V0034_POKEMON_NIDOKING")]
    ExtendedV0034PokemonNidoking,
    #[serde(rename = "EXTENDED_V0034_POKEMON_NIDOKING_NORMAL")]
    ExtendedV0034PokemonNidokingNormal,
    #[serde(rename = "EXTENDED_V0035_POKEMON_CLEFAIRY")]
    ExtendedV0035PokemonClefairy,
    #[serde(rename = "EXTENDED_V0035_POKEMON_CLEFAIRY_NORMAL")]
    ExtendedV0035PokemonClefairyNormal,
    #[serde(rename = "EXTENDED_V0036_POKEMON_CLEFABLE")]
    ExtendedV0036PokemonClefable,
    #[serde(rename = "EXTENDED_V0036_POKEMON_CLEFABLE_NORMAL")]
    ExtendedV0036PokemonClefableNormal,
    #[serde(rename = "EXTENDED_V0037_POKEMON_VULPIX")]
    ExtendedV0037PokemonVulpix,
    #[serde(rename = "EXTENDED_V0037_POKEMON_VULPIX_ALOLA")]
    ExtendedV0037PokemonVulpixAlola,
    #[serde(rename = "EXTENDED_V0037_POKEMON_VULPIX_NORMAL")]
    ExtendedV0037PokemonVulpixNormal,
    #[serde(rename = "EXTENDED_V0038_POKEMON_NINETALES")]
    ExtendedV0038PokemonNinetales,
    #[serde(rename = "EXTENDED_V0038_POKEMON_NINETALES_ALOLA")]
    ExtendedV0038PokemonNinetalesAlola,
    #[serde(rename = "EXTENDED_V0038_POKEMON_NINETALES_NORMAL")]
    ExtendedV0038PokemonNinetalesNormal,
    #[serde(rename = "EXTENDED_V0039_POKEMON_JIGGLYPUFF")]
    ExtendedV0039PokemonJigglypuff,
    #[serde(rename = "EXTENDED_V0039_POKEMON_JIGGLYPUFF_NORMAL")]
    ExtendedV0039PokemonJigglypuffNormal,
    #[serde(rename = "EXTENDED_V0040_POKEMON_WIGGLYTUFF")]
    ExtendedV0040PokemonWigglytuff,
    #[serde(rename = "EXTENDED_V0040_POKEMON_WIGGLYTUFF_NORMAL")]
    ExtendedV0040PokemonWigglytuffNormal,
    #[serde(rename = "EXTENDED_V0041_POKEMON_ZUBAT")]
    ExtendedV0041PokemonZubat,
    #[serde(rename = "EXTENDED_V0041_POKEMON_ZUBAT_HALLOWEEN_2026_01")]
    ExtendedV0041PokemonZubatHalloween202601,
    #[serde(rename = "EXTENDED_V0041_POKEMON_ZUBAT_NORMAL")]
    ExtendedV0041PokemonZubatNormal,
    #[serde(rename = "EXTENDED_V0042_POKEMON_GOLBAT")]
    ExtendedV0042PokemonGolbat,
    #[serde(rename = "EXTENDED_V0042_POKEMON_GOLBAT_HALLOWEEN_2026_01")]
    ExtendedV0042PokemonGolbatHalloween202601,
    #[serde(rename = "EXTENDED_V0042_POKEMON_GOLBAT_NORMAL")]
    ExtendedV0042PokemonGolbatNormal,
    #[serde(rename = "EXTENDED_V0043_POKEMON_ODDISH")]
    ExtendedV0043PokemonOddish,
    #[serde(rename = "EXTENDED_V0043_POKEMON_ODDISH_NORMAL")]
    ExtendedV0043PokemonOddishNormal,
    #[serde(rename = "EXTENDED_V0044_POKEMON_GLOOM")]
    ExtendedV0044PokemonGloom,
    #[serde(rename = "EXTENDED_V0044_POKEMON_GLOOM_NORMAL")]
    ExtendedV0044PokemonGloomNormal,
    #[serde(rename = "EXTENDED_V0045_POKEMON_VILEPLUME")]
    ExtendedV0045PokemonVileplume,
    #[serde(rename = "EXTENDED_V0045_POKEMON_VILEPLUME_NORMAL")]
    ExtendedV0045PokemonVileplumeNormal,
    #[serde(rename = "EXTENDED_V0046_POKEMON_PARAS")]
    ExtendedV0046PokemonParas,
    #[serde(rename = "EXTENDED_V0046_POKEMON_PARAS_NORMAL")]
    ExtendedV0046PokemonParasNormal,
    #[serde(rename = "EXTENDED_V0047_POKEMON_PARASECT")]
    ExtendedV0047PokemonParasect,
    #[serde(rename = "EXTENDED_V0047_POKEMON_PARASECT_NORMAL")]
    ExtendedV0047PokemonParasectNormal,
    #[serde(rename = "EXTENDED_V0048_POKEMON_VENONAT")]
    ExtendedV0048PokemonVenonat,
    #[serde(rename = "EXTENDED_V0048_POKEMON_VENONAT_NORMAL")]
    ExtendedV0048PokemonVenonatNormal,
    #[serde(rename = "EXTENDED_V0049_POKEMON_VENOMOTH")]
    ExtendedV0049PokemonVenomoth,
    #[serde(rename = "EXTENDED_V0049_POKEMON_VENOMOTH_NORMAL")]
    ExtendedV0049PokemonVenomothNormal,
    #[serde(rename = "EXTENDED_V0050_POKEMON_DIGLETT")]
    ExtendedV0050PokemonDiglett,
    #[serde(rename = "EXTENDED_V0050_POKEMON_DIGLETT_ALOLA")]
    ExtendedV0050PokemonDiglettAlola,
    #[serde(rename = "EXTENDED_V0050_POKEMON_DIGLETT_NORMAL")]
    ExtendedV0050PokemonDiglettNormal,
    #[serde(rename = "EXTENDED_V0051_POKEMON_DUGTRIO")]
    ExtendedV0051PokemonDugtrio,
    #[serde(rename = "EXTENDED_V0051_POKEMON_DUGTRIO_ALOLA")]
    ExtendedV0051PokemonDugtrioAlola,
    #[serde(rename = "EXTENDED_V0051_POKEMON_DUGTRIO_NORMAL")]
    ExtendedV0051PokemonDugtrioNormal,
    #[serde(rename = "EXTENDED_V0052_POKEMON_MEOWTH")]
    ExtendedV0052PokemonMeowth,
    #[serde(rename = "EXTENDED_V0052_POKEMON_MEOWTH_ALOLA")]
    ExtendedV0052PokemonMeowthAlola,
    #[serde(rename = "EXTENDED_V0052_POKEMON_MEOWTH_GALARIAN")]
    ExtendedV0052PokemonMeowthGalarian,
    #[serde(rename = "EXTENDED_V0052_POKEMON_MEOWTH_NORMAL")]
    ExtendedV0052PokemonMeowthNormal,
    #[serde(rename = "EXTENDED_V0053_POKEMON_PERSIAN")]
    ExtendedV0053PokemonPersian,
    #[serde(rename = "EXTENDED_V0053_POKEMON_PERSIAN_ALOLA")]
    ExtendedV0053PokemonPersianAlola,
    #[serde(rename = "EXTENDED_V0053_POKEMON_PERSIAN_NORMAL")]
    ExtendedV0053PokemonPersianNormal,
    #[serde(rename = "EXTENDED_V0054_POKEMON_PSYDUCK")]
    ExtendedV0054PokemonPsyduck,
    #[serde(rename = "EXTENDED_V0054_POKEMON_PSYDUCK_NORMAL")]
    ExtendedV0054PokemonPsyduckNormal,
    #[serde(rename = "EXTENDED_V0054_POKEMON_PSYDUCK_SWIM_2025")]
    ExtendedV0054PokemonPsyduckSwim2025,
    #[serde(rename = "EXTENDED_V0055_POKEMON_GOLDUCK")]
    ExtendedV0055PokemonGolduck,
    #[serde(rename = "EXTENDED_V0055_POKEMON_GOLDUCK_NORMAL")]
    ExtendedV0055PokemonGolduckNormal,
    #[serde(rename = "EXTENDED_V0056_POKEMON_MANKEY")]
    ExtendedV0056PokemonMankey,
    #[serde(rename = "EXTENDED_V0056_POKEMON_MANKEY_NORMAL")]
    ExtendedV0056PokemonMankeyNormal,
    #[serde(rename = "EXTENDED_V0057_POKEMON_PRIMEAPE")]
    ExtendedV0057PokemonPrimeape,
    #[serde(rename = "EXTENDED_V0057_POKEMON_PRIMEAPE_NORMAL")]
    ExtendedV0057PokemonPrimeapeNormal,
    #[serde(rename = "EXTENDED_V0058_POKEMON_GROWLITHE")]
    ExtendedV0058PokemonGrowlithe,
    #[serde(rename = "EXTENDED_V0058_POKEMON_GROWLITHE_HISUIAN")]
    ExtendedV0058PokemonGrowlitheHisuian,
    #[serde(rename = "EXTENDED_V0058_POKEMON_GROWLITHE_NORMAL")]
    ExtendedV0058PokemonGrowlitheNormal,
    #[serde(rename = "EXTENDED_V0059_POKEMON_ARCANINE")]
    ExtendedV0059PokemonArcanine,
    #[serde(rename = "EXTENDED_V0059_POKEMON_ARCANINE_HISUIAN")]
    ExtendedV0059PokemonArcanineHisuian,
    #[serde(rename = "EXTENDED_V0059_POKEMON_ARCANINE_NORMAL")]
    ExtendedV0059PokemonArcanineNormal,
    #[serde(rename = "EXTENDED_V0060_POKEMON_POLIWAG")]
    ExtendedV0060PokemonPoliwag,
    #[serde(rename = "EXTENDED_V0060_POKEMON_POLIWAG_NORMAL")]
    ExtendedV0060PokemonPoliwagNormal,
    #[serde(rename = "EXTENDED_V0061_POKEMON_POLIWHIRL")]
    ExtendedV0061PokemonPoliwhirl,
    #[serde(rename = "EXTENDED_V0061_POKEMON_POLIWHIRL_NORMAL")]
    ExtendedV0061PokemonPoliwhirlNormal,
    #[serde(rename = "EXTENDED_V0062_POKEMON_POLIWRATH")]
    ExtendedV0062PokemonPoliwrath,
    #[serde(rename = "EXTENDED_V0062_POKEMON_POLIWRATH_NORMAL")]
    ExtendedV0062PokemonPoliwrathNormal,
    #[serde(rename = "EXTENDED_V0063_POKEMON_ABRA")]
    ExtendedV0063PokemonAbra,
    #[serde(rename = "EXTENDED_V0063_POKEMON_ABRA_NORMAL")]
    ExtendedV0063PokemonAbraNormal,
    #[serde(rename = "EXTENDED_V0064_POKEMON_KADABRA")]
    ExtendedV0064PokemonKadabra,
    #[serde(rename = "EXTENDED_V0064_POKEMON_KADABRA_NORMAL")]
    ExtendedV0064PokemonKadabraNormal,
    #[serde(rename = "EXTENDED_V0065_POKEMON_ALAKAZAM")]
    ExtendedV0065PokemonAlakazam,
    #[serde(rename = "EXTENDED_V0065_POKEMON_ALAKAZAM_NORMAL")]
    ExtendedV0065PokemonAlakazamNormal,
    #[serde(rename = "EXTENDED_V0066_POKEMON_MACHOP")]
    ExtendedV0066PokemonMachop,
    #[serde(rename = "EXTENDED_V0066_POKEMON_MACHOP_NORMAL")]
    ExtendedV0066PokemonMachopNormal,
    #[serde(rename = "EXTENDED_V0067_POKEMON_MACHOKE")]
    ExtendedV0067PokemonMachoke,
    #[serde(rename = "EXTENDED_V0067_POKEMON_MACHOKE_NORMAL")]
    ExtendedV0067PokemonMachokeNormal,
    #[serde(rename = "EXTENDED_V0068_POKEMON_MACHAMP")]
    ExtendedV0068PokemonMachamp,
    #[serde(rename = "EXTENDED_V0068_POKEMON_MACHAMP_NORMAL")]
    ExtendedV0068PokemonMachampNormal,
    #[serde(rename = "EXTENDED_V0068_POKEMON_MACHAMP_WILDAREA_2026_01")]
    ExtendedV0068PokemonMachampWildarea202601,
    #[serde(rename = "EXTENDED_V0069_POKEMON_BELLSPROUT")]
    ExtendedV0069PokemonBellsprout,
    #[serde(rename = "EXTENDED_V0069_POKEMON_BELLSPROUT_NORMAL")]
    ExtendedV0069PokemonBellsproutNormal,
    #[serde(rename = "EXTENDED_V0070_POKEMON_WEEPINBELL")]
    ExtendedV0070PokemonWeepinbell,
    #[serde(rename = "EXTENDED_V0070_POKEMON_WEEPINBELL_NORMAL")]
    ExtendedV0070PokemonWeepinbellNormal,
    #[serde(rename = "EXTENDED_V0071_POKEMON_VICTREEBEL")]
    ExtendedV0071PokemonVictreebel,
    #[serde(rename = "EXTENDED_V0071_POKEMON_VICTREEBEL_NORMAL")]
    ExtendedV0071PokemonVictreebelNormal,
    #[serde(rename = "EXTENDED_V0072_POKEMON_TENTACOOL")]
    ExtendedV0072PokemonTentacool,
    #[serde(rename = "EXTENDED_V0072_POKEMON_TENTACOOL_NORMAL")]
    ExtendedV0072PokemonTentacoolNormal,
    #[serde(rename = "EXTENDED_V0073_POKEMON_TENTACRUEL")]
    ExtendedV0073PokemonTentacruel,
    #[serde(rename = "EXTENDED_V0073_POKEMON_TENTACRUEL_NORMAL")]
    ExtendedV0073PokemonTentacruelNormal,
    #[serde(rename = "EXTENDED_V0074_POKEMON_GEODUDE")]
    ExtendedV0074PokemonGeodude,
    #[serde(rename = "EXTENDED_V0074_POKEMON_GEODUDE_ALOLA")]
    ExtendedV0074PokemonGeodudeAlola,
    #[serde(rename = "EXTENDED_V0074_POKEMON_GEODUDE_NORMAL")]
    ExtendedV0074PokemonGeodudeNormal,
    #[serde(rename = "EXTENDED_V0075_POKEMON_GRAVELER")]
    ExtendedV0075PokemonGraveler,
    #[serde(rename = "EXTENDED_V0075_POKEMON_GRAVELER_ALOLA")]
    ExtendedV0075PokemonGravelerAlola,
    #[serde(rename = "EXTENDED_V0075_POKEMON_GRAVELER_NORMAL")]
    ExtendedV0075PokemonGravelerNormal,
    #[serde(rename = "EXTENDED_V0076_POKEMON_GOLEM")]
    ExtendedV0076PokemonGolem,
    #[serde(rename = "EXTENDED_V0076_POKEMON_GOLEM_ALOLA")]
    ExtendedV0076PokemonGolemAlola,
    #[serde(rename = "EXTENDED_V0076_POKEMON_GOLEM_NORMAL")]
    ExtendedV0076PokemonGolemNormal,
    #[serde(rename = "EXTENDED_V0077_POKEMON_PONYTA")]
    ExtendedV0077PokemonPonyta,
    #[serde(rename = "EXTENDED_V0077_POKEMON_PONYTA_GALARIAN")]
    ExtendedV0077PokemonPonytaGalarian,
    #[serde(rename = "EXTENDED_V0077_POKEMON_PONYTA_NORMAL")]
    ExtendedV0077PokemonPonytaNormal,
    #[serde(rename = "EXTENDED_V0078_POKEMON_RAPIDASH")]
    ExtendedV0078PokemonRapidash,
    #[serde(rename = "EXTENDED_V0078_POKEMON_RAPIDASH_GALARIAN")]
    ExtendedV0078PokemonRapidashGalarian,
    #[serde(rename = "EXTENDED_V0078_POKEMON_RAPIDASH_NORMAL")]
    ExtendedV0078PokemonRapidashNormal,
    #[serde(rename = "EXTENDED_V0079_POKEMON_SLOWPOKE")]
    ExtendedV0079PokemonSlowpoke,
    #[serde(rename = "EXTENDED_V0079_POKEMON_SLOWPOKE_2020")]
    ExtendedV0079PokemonSlowpoke2020,
    #[serde(rename = "EXTENDED_V0079_POKEMON_SLOWPOKE_GALARIAN")]
    ExtendedV0079PokemonSlowpokeGalarian,
    #[serde(rename = "EXTENDED_V0079_POKEMON_SLOWPOKE_NORMAL")]
    ExtendedV0079PokemonSlowpokeNormal,
    #[serde(rename = "EXTENDED_V0080_POKEMON_SLOWBRO")]
    ExtendedV0080PokemonSlowbro,
    #[serde(rename = "EXTENDED_V0080_POKEMON_SLOWBRO_2021")]
    ExtendedV0080PokemonSlowbro2021,
    #[serde(rename = "EXTENDED_V0080_POKEMON_SLOWBRO_GALARIAN")]
    ExtendedV0080PokemonSlowbroGalarian,
    #[serde(rename = "EXTENDED_V0080_POKEMON_SLOWBRO_NORMAL")]
    ExtendedV0080PokemonSlowbroNormal,
    #[serde(rename = "EXTENDED_V0081_POKEMON_MAGNEMITE")]
    ExtendedV0081PokemonMagnemite,
    #[serde(rename = "EXTENDED_V0081_POKEMON_MAGNEMITE_NORMAL")]
    ExtendedV0081PokemonMagnemiteNormal,
    #[serde(rename = "EXTENDED_V0082_POKEMON_MAGNETON")]
    ExtendedV0082PokemonMagneton,
    #[serde(rename = "EXTENDED_V0082_POKEMON_MAGNETON_NORMAL")]
    ExtendedV0082PokemonMagnetonNormal,
    #[serde(rename = "EXTENDED_V0083_POKEMON_FARFETCHD")]
    ExtendedV0083PokemonFarfetchd,
    #[serde(rename = "EXTENDED_V0083_POKEMON_FARFETCHD_GALARIAN")]
    ExtendedV0083PokemonFarfetchdGalarian,
    #[serde(rename = "EXTENDED_V0083_POKEMON_FARFETCHD_NORMAL")]
    ExtendedV0083PokemonFarfetchdNormal,
    #[serde(rename = "EXTENDED_V0084_POKEMON_DODUO")]
    ExtendedV0084PokemonDoduo,
    #[serde(rename = "EXTENDED_V0084_POKEMON_DODUO_NORMAL")]
    ExtendedV0084PokemonDoduoNormal,
    #[serde(rename = "EXTENDED_V0085_POKEMON_DODRIO")]
    ExtendedV0085PokemonDodrio,
    #[serde(rename = "EXTENDED_V0085_POKEMON_DODRIO_NORMAL")]
    ExtendedV0085PokemonDodrioNormal,
    #[serde(rename = "EXTENDED_V0086_POKEMON_SEEL")]
    ExtendedV0086PokemonSeel,
    #[serde(rename = "EXTENDED_V0086_POKEMON_SEEL_NORMAL")]
    ExtendedV0086PokemonSeelNormal,
    #[serde(rename = "EXTENDED_V0087_POKEMON_DEWGONG")]
    ExtendedV0087PokemonDewgong,
    #[serde(rename = "EXTENDED_V0087_POKEMON_DEWGONG_NORMAL")]
    ExtendedV0087PokemonDewgongNormal,
    #[serde(rename = "EXTENDED_V0088_POKEMON_GRIMER")]
    ExtendedV0088PokemonGrimer,
    #[serde(rename = "EXTENDED_V0088_POKEMON_GRIMER_ALOLA")]
    ExtendedV0088PokemonGrimerAlola,
    #[serde(rename = "EXTENDED_V0088_POKEMON_GRIMER_NORMAL")]
    ExtendedV0088PokemonGrimerNormal,
    #[serde(rename = "EXTENDED_V0089_POKEMON_MUK")]
    ExtendedV0089PokemonMuk,
    #[serde(rename = "EXTENDED_V0089_POKEMON_MUK_ALOLA")]
    ExtendedV0089PokemonMukAlola,
    #[serde(rename = "EXTENDED_V0089_POKEMON_MUK_NORMAL")]
    ExtendedV0089PokemonMukNormal,
    #[serde(rename = "EXTENDED_V0090_POKEMON_SHELLDER")]
    ExtendedV0090PokemonShellder,
    #[serde(rename = "EXTENDED_V0090_POKEMON_SHELLDER_NORMAL")]
    ExtendedV0090PokemonShellderNormal,
    #[serde(rename = "EXTENDED_V0091_POKEMON_CLOYSTER")]
    ExtendedV0091PokemonCloyster,
    #[serde(rename = "EXTENDED_V0091_POKEMON_CLOYSTER_NORMAL")]
    ExtendedV0091PokemonCloysterNormal,
    #[serde(rename = "EXTENDED_V0092_POKEMON_GASTLY")]
    ExtendedV0092PokemonGastly,
    #[serde(rename = "EXTENDED_V0092_POKEMON_GASTLY_NORMAL")]
    ExtendedV0092PokemonGastlyNormal,
    #[serde(rename = "EXTENDED_V0093_POKEMON_HAUNTER")]
    ExtendedV0093PokemonHaunter,
    #[serde(rename = "EXTENDED_V0093_POKEMON_HAUNTER_NORMAL")]
    ExtendedV0093PokemonHaunterNormal,
    #[serde(rename = "EXTENDED_V0094_POKEMON_GENGAR")]
    ExtendedV0094PokemonGengar,
    #[serde(rename = "EXTENDED_V0094_POKEMON_GENGAR_COSTUME_2020")]
    ExtendedV0094PokemonGengarCostume2020,
    #[serde(rename = "EXTENDED_V0094_POKEMON_GENGAR_NORMAL")]
    ExtendedV0094PokemonGengarNormal,
    #[serde(rename = "EXTENDED_V0095_POKEMON_ONIX")]
    ExtendedV0095PokemonOnix,
    #[serde(rename = "EXTENDED_V0095_POKEMON_ONIX_NORMAL")]
    ExtendedV0095PokemonOnixNormal,
    #[serde(rename = "EXTENDED_V0096_POKEMON_DROWZEE")]
    ExtendedV0096PokemonDrowzee,
    #[serde(rename = "EXTENDED_V0096_POKEMON_DROWZEE_NORMAL")]
    ExtendedV0096PokemonDrowzeeNormal,
    #[serde(rename = "EXTENDED_V0097_POKEMON_HYPNO")]
    ExtendedV0097PokemonHypno,
    #[serde(rename = "EXTENDED_V0097_POKEMON_HYPNO_NORMAL")]
    ExtendedV0097PokemonHypnoNormal,
    #[serde(rename = "EXTENDED_V0098_POKEMON_KRABBY")]
    ExtendedV0098PokemonKrabby,
    #[serde(rename = "EXTENDED_V0098_POKEMON_KRABBY_NORMAL")]
    ExtendedV0098PokemonKrabbyNormal,
    #[serde(rename = "EXTENDED_V0099_POKEMON_KINGLER")]
    ExtendedV0099PokemonKingler,
    #[serde(rename = "EXTENDED_V0099_POKEMON_KINGLER_NORMAL")]
    ExtendedV0099PokemonKinglerNormal,
    #[serde(rename = "EXTENDED_V0100_POKEMON_VOLTORB")]
    ExtendedV0100PokemonVoltorb,
    #[serde(rename = "EXTENDED_V0100_POKEMON_VOLTORB_HISUIAN")]
    ExtendedV0100PokemonVoltorbHisuian,
    #[serde(rename = "EXTENDED_V0100_POKEMON_VOLTORB_NORMAL")]
    ExtendedV0100PokemonVoltorbNormal,
    #[serde(rename = "EXTENDED_V0101_POKEMON_ELECTRODE")]
    ExtendedV0101PokemonElectrode,
    #[serde(rename = "EXTENDED_V0101_POKEMON_ELECTRODE_HISUIAN")]
    ExtendedV0101PokemonElectrodeHisuian,
    #[serde(rename = "EXTENDED_V0101_POKEMON_ELECTRODE_NORMAL")]
    ExtendedV0101PokemonElectrodeNormal,
    #[serde(rename = "EXTENDED_V0102_POKEMON_EXEGGCUTE")]
    ExtendedV0102PokemonExeggcute,
    #[serde(rename = "EXTENDED_V0102_POKEMON_EXEGGCUTE_NORMAL")]
    ExtendedV0102PokemonExeggcuteNormal,
    #[serde(rename = "EXTENDED_V0103_POKEMON_EXEGGUTOR")]
    ExtendedV0103PokemonExeggutor,
    #[serde(rename = "EXTENDED_V0103_POKEMON_EXEGGUTOR_ALOLA")]
    ExtendedV0103PokemonExeggutorAlola,
    #[serde(rename = "EXTENDED_V0103_POKEMON_EXEGGUTOR_NORMAL")]
    ExtendedV0103PokemonExeggutorNormal,
    #[serde(rename = "EXTENDED_V0104_POKEMON_CUBONE")]
    ExtendedV0104PokemonCubone,
    #[serde(rename = "EXTENDED_V0104_POKEMON_CUBONE_NORMAL")]
    ExtendedV0104PokemonCuboneNormal,
    #[serde(rename = "EXTENDED_V0105_POKEMON_MAROWAK")]
    ExtendedV0105PokemonMarowak,
    #[serde(rename = "EXTENDED_V0105_POKEMON_MAROWAK_ALOLA")]
    ExtendedV0105PokemonMarowakAlola,
    #[serde(rename = "EXTENDED_V0105_POKEMON_MAROWAK_NORMAL")]
    ExtendedV0105PokemonMarowakNormal,
    #[serde(rename = "EXTENDED_V0106_POKEMON_HITMONLEE")]
    ExtendedV0106PokemonHitmonlee,
    #[serde(rename = "EXTENDED_V0106_POKEMON_HITMONLEE_NORMAL")]
    ExtendedV0106PokemonHitmonleeNormal,
    #[serde(rename = "EXTENDED_V0107_POKEMON_HITMONCHAN")]
    ExtendedV0107PokemonHitmonchan,
    #[serde(rename = "EXTENDED_V0107_POKEMON_HITMONCHAN_NORMAL")]
    ExtendedV0107PokemonHitmonchanNormal,
    #[serde(rename = "EXTENDED_V0108_POKEMON_LICKITUNG")]
    ExtendedV0108PokemonLickitung,
    #[serde(rename = "EXTENDED_V0108_POKEMON_LICKITUNG_NORMAL")]
    ExtendedV0108PokemonLickitungNormal,
    #[serde(rename = "EXTENDED_V0109_POKEMON_KOFFING")]
    ExtendedV0109PokemonKoffing,
    #[serde(rename = "EXTENDED_V0109_POKEMON_KOFFING_NORMAL")]
    ExtendedV0109PokemonKoffingNormal,
    #[serde(rename = "EXTENDED_V0110_POKEMON_WEEZING")]
    ExtendedV0110PokemonWeezing,
    #[serde(rename = "EXTENDED_V0110_POKEMON_WEEZING_GALARIAN")]
    ExtendedV0110PokemonWeezingGalarian,
    #[serde(rename = "EXTENDED_V0110_POKEMON_WEEZING_NORMAL")]
    ExtendedV0110PokemonWeezingNormal,
    #[serde(rename = "EXTENDED_V0111_POKEMON_RHYHORN")]
    ExtendedV0111PokemonRhyhorn,
    #[serde(rename = "EXTENDED_V0111_POKEMON_RHYHORN_NORMAL")]
    ExtendedV0111PokemonRhyhornNormal,
    #[serde(rename = "EXTENDED_V0112_POKEMON_RHYDON")]
    ExtendedV0112PokemonRhydon,
    #[serde(rename = "EXTENDED_V0112_POKEMON_RHYDON_NORMAL")]
    ExtendedV0112PokemonRhydonNormal,
    #[serde(rename = "EXTENDED_V0113_POKEMON_CHANSEY")]
    ExtendedV0113PokemonChansey,
    #[serde(rename = "EXTENDED_V0113_POKEMON_CHANSEY_NORMAL")]
    ExtendedV0113PokemonChanseyNormal,
    #[serde(rename = "EXTENDED_V0114_POKEMON_TANGELA")]
    ExtendedV0114PokemonTangela,
    #[serde(rename = "EXTENDED_V0114_POKEMON_TANGELA_NORMAL")]
    ExtendedV0114PokemonTangelaNormal,
    #[serde(rename = "EXTENDED_V0114_POKEMON_TANGELA_WINTER_2026_01")]
    ExtendedV0114PokemonTangelaWinter202601,
    #[serde(rename = "EXTENDED_V0115_POKEMON_KANGASKHAN")]
    ExtendedV0115PokemonKangaskhan,
    #[serde(rename = "EXTENDED_V0115_POKEMON_KANGASKHAN_NORMAL")]
    ExtendedV0115PokemonKangaskhanNormal,
    #[serde(rename = "EXTENDED_V0116_POKEMON_HORSEA")]
    ExtendedV0116PokemonHorsea,
    #[serde(rename = "EXTENDED_V0116_POKEMON_HORSEA_NORMAL")]
    ExtendedV0116PokemonHorseaNormal,
    #[serde(rename = "EXTENDED_V0117_POKEMON_SEADRA")]
    ExtendedV0117PokemonSeadra,
    #[serde(rename = "EXTENDED_V0117_POKEMON_SEADRA_NORMAL")]
    ExtendedV0117PokemonSeadraNormal,
    #[serde(rename = "EXTENDED_V0118_POKEMON_GOLDEEN")]
    ExtendedV0118PokemonGoldeen,
    #[serde(rename = "EXTENDED_V0118_POKEMON_GOLDEEN_NORMAL")]
    ExtendedV0118PokemonGoldeenNormal,
    #[serde(rename = "EXTENDED_V0119_POKEMON_SEAKING")]
    ExtendedV0119PokemonSeaking,
    #[serde(rename = "EXTENDED_V0119_POKEMON_SEAKING_NORMAL")]
    ExtendedV0119PokemonSeakingNormal,
    #[serde(rename = "EXTENDED_V0120_POKEMON_STARYU")]
    ExtendedV0120PokemonStaryu,
    #[serde(rename = "EXTENDED_V0120_POKEMON_STARYU_NORMAL")]
    ExtendedV0120PokemonStaryuNormal,
    #[serde(rename = "EXTENDED_V0121_POKEMON_STARMIE")]
    ExtendedV0121PokemonStarmie,
    #[serde(rename = "EXTENDED_V0121_POKEMON_STARMIE_NORMAL")]
    ExtendedV0121PokemonStarmieNormal,
    #[serde(rename = "EXTENDED_V0122_POKEMON_MR_MIME")]
    ExtendedV0122PokemonMrMime,
    #[serde(rename = "EXTENDED_V0122_POKEMON_MR_MIME_GALARIAN")]
    ExtendedV0122PokemonMrMimeGalarian,
    #[serde(rename = "EXTENDED_V0122_POKEMON_MR_MIME_NORMAL")]
    ExtendedV0122PokemonMrMimeNormal,
    #[serde(rename = "EXTENDED_V0123_POKEMON_SCYTHER")]
    ExtendedV0123PokemonScyther,
    #[serde(rename = "EXTENDED_V0123_POKEMON_SCYTHER_NORMAL")]
    ExtendedV0123PokemonScytherNormal,
    #[serde(rename = "EXTENDED_V0124_POKEMON_JYNX")]
    ExtendedV0124PokemonJynx,
    #[serde(rename = "EXTENDED_V0124_POKEMON_JYNX_NORMAL")]
    ExtendedV0124PokemonJynxNormal,
    #[serde(rename = "EXTENDED_V0125_POKEMON_ELECTABUZZ")]
    ExtendedV0125PokemonElectabuzz,
    #[serde(rename = "EXTENDED_V0125_POKEMON_ELECTABUZZ_NORMAL")]
    ExtendedV0125PokemonElectabuzzNormal,
    #[serde(rename = "EXTENDED_V0126_POKEMON_MAGMAR")]
    ExtendedV0126PokemonMagmar,
    #[serde(rename = "EXTENDED_V0126_POKEMON_MAGMAR_NORMAL")]
    ExtendedV0126PokemonMagmarNormal,
    #[serde(rename = "EXTENDED_V0127_POKEMON_PINSIR")]
    ExtendedV0127PokemonPinsir,
    #[serde(rename = "EXTENDED_V0127_POKEMON_PINSIR_NORMAL")]
    ExtendedV0127PokemonPinsirNormal,
    #[serde(rename = "EXTENDED_V0128_POKEMON_TAUROS")]
    ExtendedV0128PokemonTauros,
    #[serde(rename = "EXTENDED_V0128_POKEMON_TAUROS_NORMAL")]
    ExtendedV0128PokemonTaurosNormal,
    #[serde(rename = "EXTENDED_V0128_POKEMON_TAUROS_PALDEA_AQUA")]
    ExtendedV0128PokemonTaurosPaldeaAqua,
    #[serde(rename = "EXTENDED_V0128_POKEMON_TAUROS_PALDEA_BLAZE")]
    ExtendedV0128PokemonTaurosPaldeaBlaze,
    #[serde(rename = "EXTENDED_V0128_POKEMON_TAUROS_PALDEA_COMBAT")]
    ExtendedV0128PokemonTaurosPaldeaCombat,
    #[serde(rename = "EXTENDED_V0129_POKEMON_MAGIKARP")]
    ExtendedV0129PokemonMagikarp,
    #[serde(rename = "EXTENDED_V0129_POKEMON_MAGIKARP_NORMAL")]
    ExtendedV0129PokemonMagikarpNormal,
    #[serde(rename = "EXTENDED_V0130_POKEMON_GYARADOS")]
    ExtendedV0130PokemonGyarados,
    #[serde(rename = "EXTENDED_V0130_POKEMON_GYARADOS_NORMAL")]
    ExtendedV0130PokemonGyaradosNormal,
    #[serde(rename = "EXTENDED_V0131_POKEMON_LAPRAS")]
    ExtendedV0131PokemonLapras,
    #[serde(rename = "EXTENDED_V0131_POKEMON_LAPRAS_COSTUME_2020")]
    ExtendedV0131PokemonLaprasCostume2020,
    #[serde(rename = "EXTENDED_V0131_POKEMON_LAPRAS_NORMAL")]
    ExtendedV0131PokemonLaprasNormal,
    #[serde(rename = "EXTENDED_V0132_POKEMON_DITTO")]
    ExtendedV0132PokemonDitto,
    #[serde(rename = "EXTENDED_V0132_POKEMON_DITTO_NORMAL")]
    ExtendedV0132PokemonDittoNormal,
    #[serde(rename = "EXTENDED_V0132_POKEMON_DITTO_SPRING_2026_A")]
    ExtendedV0132PokemonDittoSpring2026A,
    #[serde(rename = "EXTENDED_V0132_POKEMON_DITTO_SPRING_2026_B")]
    ExtendedV0132PokemonDittoSpring2026B,
    #[serde(rename = "EXTENDED_V0133_POKEMON_EEVEE")]
    ExtendedV0133PokemonEevee,
    #[serde(rename = "EXTENDED_V0133_POKEMON_EEVEE_GOFEST_2024_MTIARA")]
    ExtendedV0133PokemonEeveeGofest2024Mtiara,
    #[serde(rename = "EXTENDED_V0133_POKEMON_EEVEE_GOFEST_2024_STIARA")]
    ExtendedV0133PokemonEeveeGofest2024Stiara,
    #[serde(rename = "EXTENDED_V0133_POKEMON_EEVEE_NORMAL")]
    ExtendedV0133PokemonEeveeNormal,
    #[serde(rename = "EXTENDED_V0134_POKEMON_VAPOREON")]
    ExtendedV0134PokemonVaporeon,
    #[serde(rename = "EXTENDED_V0134_POKEMON_VAPOREON_NORMAL")]
    ExtendedV0134PokemonVaporeonNormal,
    #[serde(rename = "EXTENDED_V0135_POKEMON_JOLTEON")]
    ExtendedV0135PokemonJolteon,
    #[serde(rename = "EXTENDED_V0135_POKEMON_JOLTEON_NORMAL")]
    ExtendedV0135PokemonJolteonNormal,
    #[serde(rename = "EXTENDED_V0136_POKEMON_FLAREON")]
    ExtendedV0136PokemonFlareon,
    #[serde(rename = "EXTENDED_V0136_POKEMON_FLAREON_NORMAL")]
    ExtendedV0136PokemonFlareonNormal,
    #[serde(rename = "EXTENDED_V0137_POKEMON_PORYGON")]
    ExtendedV0137PokemonPorygon,
    #[serde(rename = "EXTENDED_V0137_POKEMON_PORYGON_NORMAL")]
    ExtendedV0137PokemonPorygonNormal,
    #[serde(rename = "EXTENDED_V0138_POKEMON_OMANYTE")]
    ExtendedV0138PokemonOmanyte,
    #[serde(rename = "EXTENDED_V0138_POKEMON_OMANYTE_NORMAL")]
    ExtendedV0138PokemonOmanyteNormal,
    #[serde(rename = "EXTENDED_V0139_POKEMON_OMASTAR")]
    ExtendedV0139PokemonOmastar,
    #[serde(rename = "EXTENDED_V0139_POKEMON_OMASTAR_NORMAL")]
    ExtendedV0139PokemonOmastarNormal,
    #[serde(rename = "EXTENDED_V0140_POKEMON_KABUTO")]
    ExtendedV0140PokemonKabuto,
    #[serde(rename = "EXTENDED_V0140_POKEMON_KABUTO_NORMAL")]
    ExtendedV0140PokemonKabutoNormal,
    #[serde(rename = "EXTENDED_V0141_POKEMON_KABUTOPS")]
    ExtendedV0141PokemonKabutops,
    #[serde(rename = "EXTENDED_V0141_POKEMON_KABUTOPS_NORMAL")]
    ExtendedV0141PokemonKabutopsNormal,
    #[serde(rename = "EXTENDED_V0142_POKEMON_AERODACTYL")]
    ExtendedV0142PokemonAerodactyl,
    #[serde(rename = "EXTENDED_V0142_POKEMON_AERODACTYL_NORMAL")]
    ExtendedV0142PokemonAerodactylNormal,
    #[serde(rename = "EXTENDED_V0142_POKEMON_AERODACTYL_SUMMER_2023")]
    ExtendedV0142PokemonAerodactylSummer2023,
    #[serde(rename = "EXTENDED_V0143_POKEMON_SNORLAX")]
    ExtendedV0143PokemonSnorlax,
    #[serde(rename = "EXTENDED_V0143_POKEMON_SNORLAX_NORMAL")]
    ExtendedV0143PokemonSnorlaxNormal,
    #[serde(rename = "EXTENDED_V0143_POKEMON_SNORLAX_WILDAREA_2024")]
    ExtendedV0143PokemonSnorlaxWildarea2024,
    #[serde(rename = "EXTENDED_V0144_POKEMON_ARTICUNO")]
    ExtendedV0144PokemonArticuno,
    #[serde(rename = "EXTENDED_V0144_POKEMON_ARTICUNO_GALARIAN")]
    ExtendedV0144PokemonArticunoGalarian,
    #[serde(rename = "EXTENDED_V0144_POKEMON_ARTICUNO_NORMAL")]
    ExtendedV0144PokemonArticunoNormal,
    #[serde(rename = "EXTENDED_V0145_POKEMON_ZAPDOS")]
    ExtendedV0145PokemonZapdos,
    #[serde(rename = "EXTENDED_V0145_POKEMON_ZAPDOS_GALARIAN")]
    ExtendedV0145PokemonZapdosGalarian,
    #[serde(rename = "EXTENDED_V0145_POKEMON_ZAPDOS_NORMAL")]
    ExtendedV0145PokemonZapdosNormal,
    #[serde(rename = "EXTENDED_V0146_POKEMON_MOLTRES")]
    ExtendedV0146PokemonMoltres,
    #[serde(rename = "EXTENDED_V0146_POKEMON_MOLTRES_GALARIAN")]
    ExtendedV0146PokemonMoltresGalarian,
    #[serde(rename = "EXTENDED_V0146_POKEMON_MOLTRES_NORMAL")]
    ExtendedV0146PokemonMoltresNormal,
    #[serde(rename = "EXTENDED_V0147_POKEMON_DRATINI")]
    ExtendedV0147PokemonDratini,
    #[serde(rename = "EXTENDED_V0147_POKEMON_DRATINI_NORMAL")]
    ExtendedV0147PokemonDratiniNormal,
    #[serde(rename = "EXTENDED_V0148_POKEMON_DRAGONAIR")]
    ExtendedV0148PokemonDragonair,
    #[serde(rename = "EXTENDED_V0148_POKEMON_DRAGONAIR_NORMAL")]
    ExtendedV0148PokemonDragonairNormal,
    #[serde(rename = "EXTENDED_V0149_POKEMON_DRAGONITE")]
    ExtendedV0149PokemonDragonite,
    #[serde(rename = "EXTENDED_V0149_POKEMON_DRAGONITE_NORMAL")]
    ExtendedV0149PokemonDragoniteNormal,
    #[serde(rename = "EXTENDED_V0150_POKEMON_MEWTWO")]
    ExtendedV0150PokemonMewtwo,
    #[serde(rename = "EXTENDED_V0150_POKEMON_MEWTWO_A")]
    ExtendedV0150PokemonMewtwoA,
    #[serde(rename = "EXTENDED_V0150_POKEMON_MEWTWO_NORMAL")]
    ExtendedV0150PokemonMewtwoNormal,
    #[serde(rename = "EXTENDED_V0151_POKEMON_MEW")]
    ExtendedV0151PokemonMew,
    #[serde(rename = "EXTENDED_V0151_POKEMON_MEW_NORMAL")]
    ExtendedV0151PokemonMewNormal,
    #[serde(rename = "EXTENDED_V0152_POKEMON_CHIKORITA")]
    ExtendedV0152PokemonChikorita,
    #[serde(rename = "EXTENDED_V0152_POKEMON_CHIKORITA_NORMAL")]
    ExtendedV0152PokemonChikoritaNormal,
    #[serde(rename = "EXTENDED_V0153_POKEMON_BAYLEEF")]
    ExtendedV0153PokemonBayleef,
    #[serde(rename = "EXTENDED_V0153_POKEMON_BAYLEEF_NORMAL")]
    ExtendedV0153PokemonBayleefNormal,
    #[serde(rename = "EXTENDED_V0154_POKEMON_MEGANIUM")]
    ExtendedV0154PokemonMeganium,
    #[serde(rename = "EXTENDED_V0154_POKEMON_MEGANIUM_NORMAL")]
    ExtendedV0154PokemonMeganiumNormal,
    #[serde(rename = "EXTENDED_V0155_POKEMON_CYNDAQUIL")]
    ExtendedV0155PokemonCyndaquil,
    #[serde(rename = "EXTENDED_V0155_POKEMON_CYNDAQUIL_NORMAL")]
    ExtendedV0155PokemonCyndaquilNormal,
    #[serde(rename = "EXTENDED_V0156_POKEMON_QUILAVA")]
    ExtendedV0156PokemonQuilava,
    #[serde(rename = "EXTENDED_V0156_POKEMON_QUILAVA_NORMAL")]
    ExtendedV0156PokemonQuilavaNormal,
    #[serde(rename = "EXTENDED_V0157_POKEMON_TYPHLOSION")]
    ExtendedV0157PokemonTyphlosion,
    #[serde(rename = "EXTENDED_V0157_POKEMON_TYPHLOSION_HISUIAN")]
    ExtendedV0157PokemonTyphlosionHisuian,
    #[serde(rename = "EXTENDED_V0157_POKEMON_TYPHLOSION_NORMAL")]
    ExtendedV0157PokemonTyphlosionNormal,
    #[serde(rename = "EXTENDED_V0158_POKEMON_TOTODILE")]
    ExtendedV0158PokemonTotodile,
    #[serde(rename = "EXTENDED_V0158_POKEMON_TOTODILE_NORMAL")]
    ExtendedV0158PokemonTotodileNormal,
    #[serde(rename = "EXTENDED_V0159_POKEMON_CROCONAW")]
    ExtendedV0159PokemonCroconaw,
    #[serde(rename = "EXTENDED_V0159_POKEMON_CROCONAW_NORMAL")]
    ExtendedV0159PokemonCroconawNormal,
    #[serde(rename = "EXTENDED_V0160_POKEMON_FERALIGATR")]
    ExtendedV0160PokemonFeraligatr,
    #[serde(rename = "EXTENDED_V0160_POKEMON_FERALIGATR_NORMAL")]
    ExtendedV0160PokemonFeraligatrNormal,
    #[serde(rename = "EXTENDED_V0161_POKEMON_SENTRET")]
    ExtendedV0161PokemonSentret,
    #[serde(rename = "EXTENDED_V0161_POKEMON_SENTRET_NORMAL")]
    ExtendedV0161PokemonSentretNormal,
    #[serde(rename = "EXTENDED_V0162_POKEMON_FURRET")]
    ExtendedV0162PokemonFurret,
    #[serde(rename = "EXTENDED_V0162_POKEMON_FURRET_NORMAL")]
    ExtendedV0162PokemonFurretNormal,
    #[serde(rename = "EXTENDED_V0163_POKEMON_HOOTHOOT")]
    ExtendedV0163PokemonHoothoot,
    #[serde(rename = "EXTENDED_V0163_POKEMON_HOOTHOOT_NORMAL")]
    ExtendedV0163PokemonHoothootNormal,
    #[serde(rename = "EXTENDED_V0164_POKEMON_NOCTOWL")]
    ExtendedV0164PokemonNoctowl,
    #[serde(rename = "EXTENDED_V0164_POKEMON_NOCTOWL_NORMAL")]
    ExtendedV0164PokemonNoctowlNormal,
    #[serde(rename = "EXTENDED_V0165_POKEMON_LEDYBA")]
    ExtendedV0165PokemonLedyba,
    #[serde(rename = "EXTENDED_V0165_POKEMON_LEDYBA_NORMAL")]
    ExtendedV0165PokemonLedybaNormal,
    #[serde(rename = "EXTENDED_V0166_POKEMON_LEDIAN")]
    ExtendedV0166PokemonLedian,
    #[serde(rename = "EXTENDED_V0166_POKEMON_LEDIAN_NORMAL")]
    ExtendedV0166PokemonLedianNormal,
    #[serde(rename = "EXTENDED_V0167_POKEMON_SPINARAK")]
    ExtendedV0167PokemonSpinarak,
    #[serde(rename = "EXTENDED_V0167_POKEMON_SPINARAK_NORMAL")]
    ExtendedV0167PokemonSpinarakNormal,
    #[serde(rename = "EXTENDED_V0168_POKEMON_ARIADOS")]
    ExtendedV0168PokemonAriados,
    #[serde(rename = "EXTENDED_V0168_POKEMON_ARIADOS_NORMAL")]
    ExtendedV0168PokemonAriadosNormal,
    #[serde(rename = "EXTENDED_V0169_POKEMON_CROBAT")]
    ExtendedV0169PokemonCrobat,
    #[serde(rename = "EXTENDED_V0169_POKEMON_CROBAT_HALLOWEEN_2026_01")]
    ExtendedV0169PokemonCrobatHalloween202601,
    #[serde(rename = "EXTENDED_V0169_POKEMON_CROBAT_NORMAL")]
    ExtendedV0169PokemonCrobatNormal,
    #[serde(rename = "EXTENDED_V0170_POKEMON_CHINCHOU")]
    ExtendedV0170PokemonChinchou,
    #[serde(rename = "EXTENDED_V0170_POKEMON_CHINCHOU_NORMAL")]
    ExtendedV0170PokemonChinchouNormal,
    #[serde(rename = "EXTENDED_V0171_POKEMON_LANTURN")]
    ExtendedV0171PokemonLanturn,
    #[serde(rename = "EXTENDED_V0171_POKEMON_LANTURN_NORMAL")]
    ExtendedV0171PokemonLanturnNormal,
    #[serde(rename = "EXTENDED_V0172_POKEMON_PICHU")]
    ExtendedV0172PokemonPichu,
    #[serde(rename = "EXTENDED_V0172_POKEMON_PICHU_NORMAL")]
    ExtendedV0172PokemonPichuNormal,
    #[serde(rename = "EXTENDED_V0173_POKEMON_CLEFFA")]
    ExtendedV0173PokemonCleffa,
    #[serde(rename = "EXTENDED_V0173_POKEMON_CLEFFA_NORMAL")]
    ExtendedV0173PokemonCleffaNormal,
    #[serde(rename = "EXTENDED_V0174_POKEMON_IGGLYBUFF")]
    ExtendedV0174PokemonIgglybuff,
    #[serde(rename = "EXTENDED_V0174_POKEMON_IGGLYBUFF_NORMAL")]
    ExtendedV0174PokemonIgglybuffNormal,
    #[serde(rename = "EXTENDED_V0175_POKEMON_TOGEPI")]
    ExtendedV0175PokemonTogepi,
    #[serde(rename = "EXTENDED_V0175_POKEMON_TOGEPI_NORMAL")]
    ExtendedV0175PokemonTogepiNormal,
    #[serde(rename = "EXTENDED_V0176_POKEMON_TOGETIC")]
    ExtendedV0176PokemonTogetic,
    #[serde(rename = "EXTENDED_V0176_POKEMON_TOGETIC_NORMAL")]
    ExtendedV0176PokemonTogeticNormal,
    #[serde(rename = "EXTENDED_V0177_POKEMON_NATU")]
    ExtendedV0177PokemonNatu,
    #[serde(rename = "EXTENDED_V0177_POKEMON_NATU_NORMAL")]
    ExtendedV0177PokemonNatuNormal,
    #[serde(rename = "EXTENDED_V0178_POKEMON_XATU")]
    ExtendedV0178PokemonXatu,
    #[serde(rename = "EXTENDED_V0178_POKEMON_XATU_NORMAL")]
    ExtendedV0178PokemonXatuNormal,
    #[serde(rename = "EXTENDED_V0179_POKEMON_MAREEP")]
    ExtendedV0179PokemonMareep,
    #[serde(rename = "EXTENDED_V0179_POKEMON_MAREEP_NORMAL")]
    ExtendedV0179PokemonMareepNormal,
    #[serde(rename = "EXTENDED_V0180_POKEMON_FLAAFFY")]
    ExtendedV0180PokemonFlaaffy,
    #[serde(rename = "EXTENDED_V0180_POKEMON_FLAAFFY_NORMAL")]
    ExtendedV0180PokemonFlaaffyNormal,
    #[serde(rename = "EXTENDED_V0181_POKEMON_AMPHAROS")]
    ExtendedV0181PokemonAmpharos,
    #[serde(rename = "EXTENDED_V0181_POKEMON_AMPHAROS_NORMAL")]
    ExtendedV0181PokemonAmpharosNormal,
    #[serde(rename = "EXTENDED_V0182_POKEMON_BELLOSSOM")]
    ExtendedV0182PokemonBellossom,
    #[serde(rename = "EXTENDED_V0182_POKEMON_BELLOSSOM_NORMAL")]
    ExtendedV0182PokemonBellossomNormal,
    #[serde(rename = "EXTENDED_V0183_POKEMON_MARILL")]
    ExtendedV0183PokemonMarill,
    #[serde(rename = "EXTENDED_V0183_POKEMON_MARILL_NORMAL")]
    ExtendedV0183PokemonMarillNormal,
    #[serde(rename = "EXTENDED_V0184_POKEMON_AZUMARILL")]
    ExtendedV0184PokemonAzumarill,
    #[serde(rename = "EXTENDED_V0184_POKEMON_AZUMARILL_NORMAL")]
    ExtendedV0184PokemonAzumarillNormal,
    #[serde(rename = "EXTENDED_V0185_POKEMON_SUDOWOODO")]
    ExtendedV0185PokemonSudowoodo,
    #[serde(rename = "EXTENDED_V0185_POKEMON_SUDOWOODO_NORMAL")]
    ExtendedV0185PokemonSudowoodoNormal,
    #[serde(rename = "EXTENDED_V0185_POKEMON_SUDOWOODO_WINTER_2025")]
    ExtendedV0185PokemonSudowoodoWinter2025,
    #[serde(rename = "EXTENDED_V0186_POKEMON_POLITOED")]
    ExtendedV0186PokemonPolitoed,
    #[serde(rename = "EXTENDED_V0186_POKEMON_POLITOED_NORMAL")]
    ExtendedV0186PokemonPolitoedNormal,
    #[serde(rename = "EXTENDED_V0187_POKEMON_HOPPIP")]
    ExtendedV0187PokemonHoppip,
    #[serde(rename = "EXTENDED_V0187_POKEMON_HOPPIP_NORMAL")]
    ExtendedV0187PokemonHoppipNormal,
    #[serde(rename = "EXTENDED_V0188_POKEMON_SKIPLOOM")]
    ExtendedV0188PokemonSkiploom,
    #[serde(rename = "EXTENDED_V0188_POKEMON_SKIPLOOM_NORMAL")]
    ExtendedV0188PokemonSkiploomNormal,
    #[serde(rename = "EXTENDED_V0189_POKEMON_JUMPLUFF")]
    ExtendedV0189PokemonJumpluff,
    #[serde(rename = "EXTENDED_V0189_POKEMON_JUMPLUFF_NORMAL")]
    ExtendedV0189PokemonJumpluffNormal,
    #[serde(rename = "EXTENDED_V0190_POKEMON_AIPOM")]
    ExtendedV0190PokemonAipom,
    #[serde(rename = "EXTENDED_V0190_POKEMON_AIPOM_NORMAL")]
    ExtendedV0190PokemonAipomNormal,
    #[serde(rename = "EXTENDED_V0191_POKEMON_SUNKERN")]
    ExtendedV0191PokemonSunkern,
    #[serde(rename = "EXTENDED_V0191_POKEMON_SUNKERN_NORMAL")]
    ExtendedV0191PokemonSunkernNormal,
    #[serde(rename = "EXTENDED_V0192_POKEMON_SUNFLORA")]
    ExtendedV0192PokemonSunflora,
    #[serde(rename = "EXTENDED_V0192_POKEMON_SUNFLORA_NORMAL")]
    ExtendedV0192PokemonSunfloraNormal,
    #[serde(rename = "EXTENDED_V0193_POKEMON_YANMA")]
    ExtendedV0193PokemonYanma,
    #[serde(rename = "EXTENDED_V0193_POKEMON_YANMA_NORMAL")]
    ExtendedV0193PokemonYanmaNormal,
    #[serde(rename = "EXTENDED_V0194_POKEMON_WOOPER")]
    ExtendedV0194PokemonWooper,
    #[serde(rename = "EXTENDED_V0194_POKEMON_WOOPER_NORMAL")]
    ExtendedV0194PokemonWooperNormal,
    #[serde(rename = "EXTENDED_V0194_POKEMON_WOOPER_PALDEA")]
    ExtendedV0194PokemonWooperPaldea,
    #[serde(rename = "EXTENDED_V0194_POKEMON_WOOPER_PALDEA_WINTER_2026_01")]
    ExtendedV0194PokemonWooperPaldeaWinter202601,
    #[serde(rename = "EXTENDED_V0195_POKEMON_QUAGSIRE")]
    ExtendedV0195PokemonQuagsire,
    #[serde(rename = "EXTENDED_V0195_POKEMON_QUAGSIRE_NORMAL")]
    ExtendedV0195PokemonQuagsireNormal,
    #[serde(rename = "EXTENDED_V0196_POKEMON_ESPEON")]
    ExtendedV0196PokemonEspeon,
    #[serde(rename = "EXTENDED_V0196_POKEMON_ESPEON_GOFEST_2024_SSCARF")]
    ExtendedV0196PokemonEspeonGofest2024Sscarf,
    #[serde(rename = "EXTENDED_V0196_POKEMON_ESPEON_NORMAL")]
    ExtendedV0196PokemonEspeonNormal,
    #[serde(rename = "EXTENDED_V0197_POKEMON_UMBREON")]
    ExtendedV0197PokemonUmbreon,
    #[serde(rename = "EXTENDED_V0197_POKEMON_UMBREON_GOFEST_2024_MSCARF")]
    ExtendedV0197PokemonUmbreonGofest2024Mscarf,
    #[serde(rename = "EXTENDED_V0197_POKEMON_UMBREON_NORMAL")]
    ExtendedV0197PokemonUmbreonNormal,
    #[serde(rename = "EXTENDED_V0198_POKEMON_MURKROW")]
    ExtendedV0198PokemonMurkrow,
    #[serde(rename = "EXTENDED_V0198_POKEMON_MURKROW_NORMAL")]
    ExtendedV0198PokemonMurkrowNormal,
    #[serde(rename = "EXTENDED_V0199_POKEMON_SLOWKING")]
    ExtendedV0199PokemonSlowking,
    #[serde(rename = "EXTENDED_V0199_POKEMON_SLOWKING_2022")]
    ExtendedV0199PokemonSlowking2022,
    #[serde(rename = "EXTENDED_V0199_POKEMON_SLOWKING_GALARIAN")]
    ExtendedV0199PokemonSlowkingGalarian,
    #[serde(rename = "EXTENDED_V0199_POKEMON_SLOWKING_NORMAL")]
    ExtendedV0199PokemonSlowkingNormal,
    #[serde(rename = "EXTENDED_V0200_POKEMON_MISDREAVUS")]
    ExtendedV0200PokemonMisdreavus,
    #[serde(rename = "EXTENDED_V0200_POKEMON_MISDREAVUS_NORMAL")]
    ExtendedV0200PokemonMisdreavusNormal,
    #[serde(rename = "EXTENDED_V0201_POKEMON_UNOWN")]
    ExtendedV0201PokemonUnown,
    #[serde(rename = "EXTENDED_V0201_POKEMON_UNOWN_A")]
    ExtendedV0201PokemonUnownA,
    #[serde(rename = "EXTENDED_V0201_POKEMON_UNOWN_B")]
    ExtendedV0201PokemonUnownB,
    #[serde(rename = "EXTENDED_V0201_POKEMON_UNOWN_C")]
    ExtendedV0201PokemonUnownC,
    #[serde(rename = "EXTENDED_V0201_POKEMON_UNOWN_D")]
    ExtendedV0201PokemonUnownD,
    #[serde(rename = "EXTENDED_V0201_POKEMON_UNOWN_E")]
    ExtendedV0201PokemonUnownE,
    #[serde(rename = "EXTENDED_V0201_POKEMON_UNOWN_EXCLAMATION_POINT")]
    ExtendedV0201PokemonUnownExclamationPoint,
    #[serde(rename = "EXTENDED_V0201_POKEMON_UNOWN_F")]
    ExtendedV0201PokemonUnownF,
    #[serde(rename = "EXTENDED_V0201_POKEMON_UNOWN_G")]
    ExtendedV0201PokemonUnownG,
    #[serde(rename = "EXTENDED_V0201_POKEMON_UNOWN_H")]
    ExtendedV0201PokemonUnownH,
    #[serde(rename = "EXTENDED_V0201_POKEMON_UNOWN_I")]
    ExtendedV0201PokemonUnownI,
    #[serde(rename = "EXTENDED_V0201_POKEMON_UNOWN_J")]
    ExtendedV0201PokemonUnownJ,
    #[serde(rename = "EXTENDED_V0201_POKEMON_UNOWN_K")]
    ExtendedV0201PokemonUnownK,
    #[serde(rename = "EXTENDED_V0201_POKEMON_UNOWN_L")]
    ExtendedV0201PokemonUnownL,
    #[serde(rename = "EXTENDED_V0201_POKEMON_UNOWN_M")]
    ExtendedV0201PokemonUnownM,
    #[serde(rename = "EXTENDED_V0201_POKEMON_UNOWN_N")]
    ExtendedV0201PokemonUnownN,
    #[serde(rename = "EXTENDED_V0201_POKEMON_UNOWN_O")]
    ExtendedV0201PokemonUnownO,
    #[serde(rename = "EXTENDED_V0201_POKEMON_UNOWN_P")]
    ExtendedV0201PokemonUnownP,
    #[serde(rename = "EXTENDED_V0201_POKEMON_UNOWN_Q")]
    ExtendedV0201PokemonUnownQ,
    #[serde(rename = "EXTENDED_V0201_POKEMON_UNOWN_QUESTION_MARK")]
    ExtendedV0201PokemonUnownQuestionMark,
    #[serde(rename = "EXTENDED_V0201_POKEMON_UNOWN_R")]
    ExtendedV0201PokemonUnownR,
    #[serde(rename = "EXTENDED_V0201_POKEMON_UNOWN_S")]
    ExtendedV0201PokemonUnownS,
    #[serde(rename = "EXTENDED_V0201_POKEMON_UNOWN_T")]
    ExtendedV0201PokemonUnownT,
    #[serde(rename = "EXTENDED_V0201_POKEMON_UNOWN_U")]
    ExtendedV0201PokemonUnownU,
    #[serde(rename = "EXTENDED_V0201_POKEMON_UNOWN_V")]
    ExtendedV0201PokemonUnownV,
    #[serde(rename = "EXTENDED_V0201_POKEMON_UNOWN_W")]
    ExtendedV0201PokemonUnownW,
    #[serde(rename = "EXTENDED_V0201_POKEMON_UNOWN_X")]
    ExtendedV0201PokemonUnownX,
    #[serde(rename = "EXTENDED_V0201_POKEMON_UNOWN_Y")]
    ExtendedV0201PokemonUnownY,
    #[serde(rename = "EXTENDED_V0201_POKEMON_UNOWN_Z")]
    ExtendedV0201PokemonUnownZ,
    #[serde(rename = "EXTENDED_V0202_POKEMON_WOBBUFFET")]
    ExtendedV0202PokemonWobbuffet,
    #[serde(rename = "EXTENDED_V0202_POKEMON_WOBBUFFET_NORMAL")]
    ExtendedV0202PokemonWobbuffetNormal,
    #[serde(rename = "EXTENDED_V0203_POKEMON_GIRAFARIG")]
    ExtendedV0203PokemonGirafarig,
    #[serde(rename = "EXTENDED_V0203_POKEMON_GIRAFARIG_NORMAL")]
    ExtendedV0203PokemonGirafarigNormal,
    #[serde(rename = "EXTENDED_V0204_POKEMON_PINECO")]
    ExtendedV0204PokemonPineco,
    #[serde(rename = "EXTENDED_V0204_POKEMON_PINECO_NORMAL")]
    ExtendedV0204PokemonPinecoNormal,
    #[serde(rename = "EXTENDED_V0205_POKEMON_FORRETRESS")]
    ExtendedV0205PokemonForretress,
    #[serde(rename = "EXTENDED_V0205_POKEMON_FORRETRESS_NORMAL")]
    ExtendedV0205PokemonForretressNormal,
    #[serde(rename = "EXTENDED_V0206_POKEMON_DUNSPARCE")]
    ExtendedV0206PokemonDunsparce,
    #[serde(rename = "EXTENDED_V0206_POKEMON_DUNSPARCE_NORMAL")]
    ExtendedV0206PokemonDunsparceNormal,
    #[serde(rename = "EXTENDED_V0207_POKEMON_GLIGAR")]
    ExtendedV0207PokemonGligar,
    #[serde(rename = "EXTENDED_V0207_POKEMON_GLIGAR_NORMAL")]
    ExtendedV0207PokemonGligarNormal,
    #[serde(rename = "EXTENDED_V0208_POKEMON_STEELIX")]
    ExtendedV0208PokemonSteelix,
    #[serde(rename = "EXTENDED_V0208_POKEMON_STEELIX_NORMAL")]
    ExtendedV0208PokemonSteelixNormal,
    #[serde(rename = "EXTENDED_V0209_POKEMON_SNUBBULL")]
    ExtendedV0209PokemonSnubbull,
    #[serde(rename = "EXTENDED_V0209_POKEMON_SNUBBULL_NORMAL")]
    ExtendedV0209PokemonSnubbullNormal,
    #[serde(rename = "EXTENDED_V0210_POKEMON_GRANBULL")]
    ExtendedV0210PokemonGranbull,
    #[serde(rename = "EXTENDED_V0210_POKEMON_GRANBULL_NORMAL")]
    ExtendedV0210PokemonGranbullNormal,
    #[serde(rename = "EXTENDED_V0211_POKEMON_QWILFISH")]
    ExtendedV0211PokemonQwilfish,
    #[serde(rename = "EXTENDED_V0211_POKEMON_QWILFISH_HISUIAN")]
    ExtendedV0211PokemonQwilfishHisuian,
    #[serde(rename = "EXTENDED_V0211_POKEMON_QWILFISH_NORMAL")]
    ExtendedV0211PokemonQwilfishNormal,
    #[serde(rename = "EXTENDED_V0212_POKEMON_SCIZOR")]
    ExtendedV0212PokemonScizor,
    #[serde(rename = "EXTENDED_V0212_POKEMON_SCIZOR_NORMAL")]
    ExtendedV0212PokemonScizorNormal,
    #[serde(rename = "EXTENDED_V0213_POKEMON_SHUCKLE")]
    ExtendedV0213PokemonShuckle,
    #[serde(rename = "EXTENDED_V0213_POKEMON_SHUCKLE_NORMAL")]
    ExtendedV0213PokemonShuckleNormal,
    #[serde(rename = "EXTENDED_V0214_POKEMON_HERACROSS")]
    ExtendedV0214PokemonHeracross,
    #[serde(rename = "EXTENDED_V0214_POKEMON_HERACROSS_NORMAL")]
    ExtendedV0214PokemonHeracrossNormal,
    #[serde(rename = "EXTENDED_V0215_POKEMON_SNEASEL")]
    ExtendedV0215PokemonSneasel,
    #[serde(rename = "EXTENDED_V0215_POKEMON_SNEASEL_HISUIAN")]
    ExtendedV0215PokemonSneaselHisuian,
    #[serde(rename = "EXTENDED_V0215_POKEMON_SNEASEL_NORMAL")]
    ExtendedV0215PokemonSneaselNormal,
    #[serde(rename = "EXTENDED_V0216_POKEMON_TEDDIURSA")]
    ExtendedV0216PokemonTeddiursa,
    #[serde(rename = "EXTENDED_V0216_POKEMON_TEDDIURSA_NORMAL")]
    ExtendedV0216PokemonTeddiursaNormal,
    #[serde(rename = "EXTENDED_V0217_POKEMON_URSARING")]
    ExtendedV0217PokemonUrsaring,
    #[serde(rename = "EXTENDED_V0217_POKEMON_URSARING_NORMAL")]
    ExtendedV0217PokemonUrsaringNormal,
    #[serde(rename = "EXTENDED_V0218_POKEMON_SLUGMA")]
    ExtendedV0218PokemonSlugma,
    #[serde(rename = "EXTENDED_V0218_POKEMON_SLUGMA_NORMAL")]
    ExtendedV0218PokemonSlugmaNormal,
    #[serde(rename = "EXTENDED_V0219_POKEMON_MAGCARGO")]
    ExtendedV0219PokemonMagcargo,
    #[serde(rename = "EXTENDED_V0219_POKEMON_MAGCARGO_NORMAL")]
    ExtendedV0219PokemonMagcargoNormal,
    #[serde(rename = "EXTENDED_V0220_POKEMON_SWINUB")]
    ExtendedV0220PokemonSwinub,
    #[serde(rename = "EXTENDED_V0220_POKEMON_SWINUB_NORMAL")]
    ExtendedV0220PokemonSwinubNormal,
    #[serde(rename = "EXTENDED_V0221_POKEMON_PILOSWINE")]
    ExtendedV0221PokemonPiloswine,
    #[serde(rename = "EXTENDED_V0221_POKEMON_PILOSWINE_NORMAL")]
    ExtendedV0221PokemonPiloswineNormal,
    #[serde(rename = "EXTENDED_V0222_POKEMON_CORSOLA")]
    ExtendedV0222PokemonCorsola,
    #[serde(rename = "EXTENDED_V0222_POKEMON_CORSOLA_GALARIAN")]
    ExtendedV0222PokemonCorsolaGalarian,
    #[serde(rename = "EXTENDED_V0222_POKEMON_CORSOLA_NORMAL")]
    ExtendedV0222PokemonCorsolaNormal,
    #[serde(rename = "EXTENDED_V0222_POKEMON_CORSOLA_SPRING_2026")]
    ExtendedV0222PokemonCorsolaSpring2026,
    #[serde(rename = "EXTENDED_V0223_POKEMON_REMORAID")]
    ExtendedV0223PokemonRemoraid,
    #[serde(rename = "EXTENDED_V0223_POKEMON_REMORAID_NORMAL")]
    ExtendedV0223PokemonRemoraidNormal,
    #[serde(rename = "EXTENDED_V0224_POKEMON_OCTILLERY")]
    ExtendedV0224PokemonOctillery,
    #[serde(rename = "EXTENDED_V0224_POKEMON_OCTILLERY_NORMAL")]
    ExtendedV0224PokemonOctilleryNormal,
    #[serde(rename = "EXTENDED_V0225_POKEMON_DELIBIRD")]
    ExtendedV0225PokemonDelibird,
    #[serde(rename = "EXTENDED_V0225_POKEMON_DELIBIRD_NORMAL")]
    ExtendedV0225PokemonDelibirdNormal,
    #[serde(rename = "EXTENDED_V0225_POKEMON_DELIBIRD_WINTER_2020")]
    ExtendedV0225PokemonDelibirdWinter2020,
    #[serde(rename = "EXTENDED_V0226_POKEMON_MANTINE")]
    ExtendedV0226PokemonMantine,
    #[serde(rename = "EXTENDED_V0226_POKEMON_MANTINE_NORMAL")]
    ExtendedV0226PokemonMantineNormal,
    #[serde(rename = "EXTENDED_V0227_POKEMON_SKARMORY")]
    ExtendedV0227PokemonSkarmory,
    #[serde(rename = "EXTENDED_V0227_POKEMON_SKARMORY_NORMAL")]
    ExtendedV0227PokemonSkarmoryNormal,
    #[serde(rename = "EXTENDED_V0228_POKEMON_HOUNDOUR")]
    ExtendedV0228PokemonHoundour,
    #[serde(rename = "EXTENDED_V0228_POKEMON_HOUNDOUR_NORMAL")]
    ExtendedV0228PokemonHoundourNormal,
    #[serde(rename = "EXTENDED_V0229_POKEMON_HOUNDOOM")]
    ExtendedV0229PokemonHoundoom,
    #[serde(rename = "EXTENDED_V0229_POKEMON_HOUNDOOM_NORMAL")]
    ExtendedV0229PokemonHoundoomNormal,
    #[serde(rename = "EXTENDED_V0230_POKEMON_KINGDRA")]
    ExtendedV0230PokemonKingdra,
    #[serde(rename = "EXTENDED_V0230_POKEMON_KINGDRA_NORMAL")]
    ExtendedV0230PokemonKingdraNormal,
    #[serde(rename = "EXTENDED_V0231_POKEMON_PHANPY")]
    ExtendedV0231PokemonPhanpy,
    #[serde(rename = "EXTENDED_V0231_POKEMON_PHANPY_NORMAL")]
    ExtendedV0231PokemonPhanpyNormal,
    #[serde(rename = "EXTENDED_V0232_POKEMON_DONPHAN")]
    ExtendedV0232PokemonDonphan,
    #[serde(rename = "EXTENDED_V0232_POKEMON_DONPHAN_NORMAL")]
    ExtendedV0232PokemonDonphanNormal,
    #[serde(rename = "EXTENDED_V0233_POKEMON_PORYGON2")]
    ExtendedV0233PokemonPorygon2,
    #[serde(rename = "EXTENDED_V0233_POKEMON_PORYGON2_NORMAL")]
    ExtendedV0233PokemonPorygon2Normal,
    #[serde(rename = "EXTENDED_V0234_POKEMON_STANTLER")]
    ExtendedV0234PokemonStantler,
    #[serde(rename = "EXTENDED_V0234_POKEMON_STANTLER_NORMAL")]
    ExtendedV0234PokemonStantlerNormal,
    #[serde(rename = "EXTENDED_V0235_POKEMON_SMEARGLE")]
    ExtendedV0235PokemonSmeargle,
    #[serde(rename = "EXTENDED_V0235_POKEMON_SMEARGLE_NORMAL")]
    ExtendedV0235PokemonSmeargleNormal,
    #[serde(rename = "EXTENDED_V0236_POKEMON_TYROGUE")]
    ExtendedV0236PokemonTyrogue,
    #[serde(rename = "EXTENDED_V0236_POKEMON_TYROGUE_NORMAL")]
    ExtendedV0236PokemonTyrogueNormal,
    #[serde(rename = "EXTENDED_V0237_POKEMON_HITMONTOP")]
    ExtendedV0237PokemonHitmontop,
    #[serde(rename = "EXTENDED_V0237_POKEMON_HITMONTOP_NORMAL")]
    ExtendedV0237PokemonHitmontopNormal,
    #[serde(rename = "EXTENDED_V0238_POKEMON_SMOOCHUM")]
    ExtendedV0238PokemonSmoochum,
    #[serde(rename = "EXTENDED_V0238_POKEMON_SMOOCHUM_NORMAL")]
    ExtendedV0238PokemonSmoochumNormal,
    #[serde(rename = "EXTENDED_V0239_POKEMON_ELEKID")]
    ExtendedV0239PokemonElekid,
    #[serde(rename = "EXTENDED_V0239_POKEMON_ELEKID_NORMAL")]
    ExtendedV0239PokemonElekidNormal,
    #[serde(rename = "EXTENDED_V0240_POKEMON_MAGBY")]
    ExtendedV0240PokemonMagby,
    #[serde(rename = "EXTENDED_V0240_POKEMON_MAGBY_NORMAL")]
    ExtendedV0240PokemonMagbyNormal,
    #[serde(rename = "EXTENDED_V0241_POKEMON_MILTANK")]
    ExtendedV0241PokemonMiltank,
    #[serde(rename = "EXTENDED_V0241_POKEMON_MILTANK_NORMAL")]
    ExtendedV0241PokemonMiltankNormal,
    #[serde(rename = "EXTENDED_V0242_POKEMON_BLISSEY")]
    ExtendedV0242PokemonBlissey,
    #[serde(rename = "EXTENDED_V0242_POKEMON_BLISSEY_NORMAL")]
    ExtendedV0242PokemonBlisseyNormal,
    #[serde(rename = "EXTENDED_V0243_POKEMON_RAIKOU")]
    ExtendedV0243PokemonRaikou,
    #[serde(rename = "EXTENDED_V0243_POKEMON_RAIKOU_NORMAL")]
    ExtendedV0243PokemonRaikouNormal,
    #[serde(rename = "EXTENDED_V0243_POKEMON_RAIKOU_S")]
    ExtendedV0243PokemonRaikouS,
    #[serde(rename = "EXTENDED_V0244_POKEMON_ENTEI")]
    ExtendedV0244PokemonEntei,
    #[serde(rename = "EXTENDED_V0244_POKEMON_ENTEI_NORMAL")]
    ExtendedV0244PokemonEnteiNormal,
    #[serde(rename = "EXTENDED_V0244_POKEMON_ENTEI_S")]
    ExtendedV0244PokemonEnteiS,
    #[serde(rename = "EXTENDED_V0245_POKEMON_SUICUNE")]
    ExtendedV0245PokemonSuicune,
    #[serde(rename = "EXTENDED_V0245_POKEMON_SUICUNE_NORMAL")]
    ExtendedV0245PokemonSuicuneNormal,
    #[serde(rename = "EXTENDED_V0245_POKEMON_SUICUNE_S")]
    ExtendedV0245PokemonSuicuneS,
    #[serde(rename = "EXTENDED_V0246_POKEMON_LARVITAR")]
    ExtendedV0246PokemonLarvitar,
    #[serde(rename = "EXTENDED_V0246_POKEMON_LARVITAR_NORMAL")]
    ExtendedV0246PokemonLarvitarNormal,
    #[serde(rename = "EXTENDED_V0247_POKEMON_PUPITAR")]
    ExtendedV0247PokemonPupitar,
    #[serde(rename = "EXTENDED_V0247_POKEMON_PUPITAR_NORMAL")]
    ExtendedV0247PokemonPupitarNormal,
    #[serde(rename = "EXTENDED_V0248_POKEMON_TYRANITAR")]
    ExtendedV0248PokemonTyranitar,
    #[serde(rename = "EXTENDED_V0248_POKEMON_TYRANITAR_NORMAL")]
    ExtendedV0248PokemonTyranitarNormal,
    #[serde(rename = "EXTENDED_V0249_POKEMON_LUGIA")]
    ExtendedV0249PokemonLugia,
    #[serde(rename = "EXTENDED_V0249_POKEMON_LUGIA_NORMAL")]
    ExtendedV0249PokemonLugiaNormal,
    #[serde(rename = "EXTENDED_V0249_POKEMON_LUGIA_S")]
    ExtendedV0249PokemonLugiaS,
    #[serde(rename = "EXTENDED_V0250_POKEMON_HO_OH")]
    ExtendedV0250PokemonHoOh,
    #[serde(rename = "EXTENDED_V0250_POKEMON_HO_OH_NORMAL")]
    ExtendedV0250PokemonHoOhNormal,
    #[serde(rename = "EXTENDED_V0250_POKEMON_HO_OH_S")]
    ExtendedV0250PokemonHoOhS,
    #[serde(rename = "EXTENDED_V0251_POKEMON_CELEBI")]
    ExtendedV0251PokemonCelebi,
    #[serde(rename = "EXTENDED_V0251_POKEMON_CELEBI_NORMAL")]
    ExtendedV0251PokemonCelebiNormal,
    #[serde(rename = "EXTENDED_V0252_POKEMON_TREECKO")]
    ExtendedV0252PokemonTreecko,
    #[serde(rename = "EXTENDED_V0252_POKEMON_TREECKO_NORMAL")]
    ExtendedV0252PokemonTreeckoNormal,
    #[serde(rename = "EXTENDED_V0253_POKEMON_GROVYLE")]
    ExtendedV0253PokemonGrovyle,
    #[serde(rename = "EXTENDED_V0253_POKEMON_GROVYLE_NORMAL")]
    ExtendedV0253PokemonGrovyleNormal,
    #[serde(rename = "EXTENDED_V0254_POKEMON_SCEPTILE")]
    ExtendedV0254PokemonSceptile,
    #[serde(rename = "EXTENDED_V0254_POKEMON_SCEPTILE_NORMAL")]
    ExtendedV0254PokemonSceptileNormal,
    #[serde(rename = "EXTENDED_V0255_POKEMON_TORCHIC")]
    ExtendedV0255PokemonTorchic,
    #[serde(rename = "EXTENDED_V0255_POKEMON_TORCHIC_NORMAL")]
    ExtendedV0255PokemonTorchicNormal,
    #[serde(rename = "EXTENDED_V0256_POKEMON_COMBUSKEN")]
    ExtendedV0256PokemonCombusken,
    #[serde(rename = "EXTENDED_V0256_POKEMON_COMBUSKEN_NORMAL")]
    ExtendedV0256PokemonCombuskenNormal,
    #[serde(rename = "EXTENDED_V0257_POKEMON_BLAZIKEN")]
    ExtendedV0257PokemonBlaziken,
    #[serde(rename = "EXTENDED_V0257_POKEMON_BLAZIKEN_NORMAL")]
    ExtendedV0257PokemonBlazikenNormal,
    #[serde(rename = "EXTENDED_V0258_POKEMON_MUDKIP")]
    ExtendedV0258PokemonMudkip,
    #[serde(rename = "EXTENDED_V0258_POKEMON_MUDKIP_NORMAL")]
    ExtendedV0258PokemonMudkipNormal,
    #[serde(rename = "EXTENDED_V0259_POKEMON_MARSHTOMP")]
    ExtendedV0259PokemonMarshtomp,
    #[serde(rename = "EXTENDED_V0259_POKEMON_MARSHTOMP_NORMAL")]
    ExtendedV0259PokemonMarshtompNormal,
    #[serde(rename = "EXTENDED_V0260_POKEMON_SWAMPERT")]
    ExtendedV0260PokemonSwampert,
    #[serde(rename = "EXTENDED_V0260_POKEMON_SWAMPERT_NORMAL")]
    ExtendedV0260PokemonSwampertNormal,
    #[serde(rename = "EXTENDED_V0261_POKEMON_POOCHYENA")]
    ExtendedV0261PokemonPoochyena,
    #[serde(rename = "EXTENDED_V0261_POKEMON_POOCHYENA_NORMAL")]
    ExtendedV0261PokemonPoochyenaNormal,
    #[serde(rename = "EXTENDED_V0262_POKEMON_MIGHTYENA")]
    ExtendedV0262PokemonMightyena,
    #[serde(rename = "EXTENDED_V0262_POKEMON_MIGHTYENA_NORMAL")]
    ExtendedV0262PokemonMightyenaNormal,
    #[serde(rename = "EXTENDED_V0263_POKEMON_ZIGZAGOON")]
    ExtendedV0263PokemonZigzagoon,
    #[serde(rename = "EXTENDED_V0263_POKEMON_ZIGZAGOON_GALARIAN")]
    ExtendedV0263PokemonZigzagoonGalarian,
    #[serde(rename = "EXTENDED_V0263_POKEMON_ZIGZAGOON_NORMAL")]
    ExtendedV0263PokemonZigzagoonNormal,
    #[serde(rename = "EXTENDED_V0264_POKEMON_LINOONE")]
    ExtendedV0264PokemonLinoone,
    #[serde(rename = "EXTENDED_V0264_POKEMON_LINOONE_GALARIAN")]
    ExtendedV0264PokemonLinooneGalarian,
    #[serde(rename = "EXTENDED_V0264_POKEMON_LINOONE_NORMAL")]
    ExtendedV0264PokemonLinooneNormal,
    #[serde(rename = "EXTENDED_V0265_POKEMON_WURMPLE")]
    ExtendedV0265PokemonWurmple,
    #[serde(rename = "EXTENDED_V0265_POKEMON_WURMPLE_NORMAL")]
    ExtendedV0265PokemonWurmpleNormal,
    #[serde(rename = "EXTENDED_V0266_POKEMON_SILCOON")]
    ExtendedV0266PokemonSilcoon,
    #[serde(rename = "EXTENDED_V0266_POKEMON_SILCOON_NORMAL")]
    ExtendedV0266PokemonSilcoonNormal,
    #[serde(rename = "EXTENDED_V0267_POKEMON_BEAUTIFLY")]
    ExtendedV0267PokemonBeautifly,
    #[serde(rename = "EXTENDED_V0267_POKEMON_BEAUTIFLY_NORMAL")]
    ExtendedV0267PokemonBeautiflyNormal,
    #[serde(rename = "EXTENDED_V0268_POKEMON_CASCOON")]
    ExtendedV0268PokemonCascoon,
    #[serde(rename = "EXTENDED_V0268_POKEMON_CASCOON_NORMAL")]
    ExtendedV0268PokemonCascoonNormal,
    #[serde(rename = "EXTENDED_V0269_POKEMON_DUSTOX")]
    ExtendedV0269PokemonDustox,
    #[serde(rename = "EXTENDED_V0269_POKEMON_DUSTOX_NORMAL")]
    ExtendedV0269PokemonDustoxNormal,
    #[serde(rename = "EXTENDED_V0270_POKEMON_LOTAD")]
    ExtendedV0270PokemonLotad,
    #[serde(rename = "EXTENDED_V0270_POKEMON_LOTAD_NORMAL")]
    ExtendedV0270PokemonLotadNormal,
    #[serde(rename = "EXTENDED_V0271_POKEMON_LOMBRE")]
    ExtendedV0271PokemonLombre,
    #[serde(rename = "EXTENDED_V0271_POKEMON_LOMBRE_NORMAL")]
    ExtendedV0271PokemonLombreNormal,
    #[serde(rename = "EXTENDED_V0272_POKEMON_LUDICOLO")]
    ExtendedV0272PokemonLudicolo,
    #[serde(rename = "EXTENDED_V0272_POKEMON_LUDICOLO_NORMAL")]
    ExtendedV0272PokemonLudicoloNormal,
    #[serde(rename = "EXTENDED_V0273_POKEMON_SEEDOT")]
    ExtendedV0273PokemonSeedot,
    #[serde(rename = "EXTENDED_V0273_POKEMON_SEEDOT_NORMAL")]
    ExtendedV0273PokemonSeedotNormal,
    #[serde(rename = "EXTENDED_V0274_POKEMON_NUZLEAF")]
    ExtendedV0274PokemonNuzleaf,
    #[serde(rename = "EXTENDED_V0274_POKEMON_NUZLEAF_NORMAL")]
    ExtendedV0274PokemonNuzleafNormal,
    #[serde(rename = "EXTENDED_V0275_POKEMON_SHIFTRY")]
    ExtendedV0275PokemonShiftry,
    #[serde(rename = "EXTENDED_V0275_POKEMON_SHIFTRY_NORMAL")]
    ExtendedV0275PokemonShiftryNormal,
    #[serde(rename = "EXTENDED_V0276_POKEMON_TAILLOW")]
    ExtendedV0276PokemonTaillow,
    #[serde(rename = "EXTENDED_V0276_POKEMON_TAILLOW_NORMAL")]
    ExtendedV0276PokemonTaillowNormal,
    #[serde(rename = "EXTENDED_V0277_POKEMON_SWELLOW")]
    ExtendedV0277PokemonSwellow,
    #[serde(rename = "EXTENDED_V0277_POKEMON_SWELLOW_NORMAL")]
    ExtendedV0277PokemonSwellowNormal,
    #[serde(rename = "EXTENDED_V0278_POKEMON_WINGULL")]
    ExtendedV0278PokemonWingull,
    #[serde(rename = "EXTENDED_V0278_POKEMON_WINGULL_NORMAL")]
    ExtendedV0278PokemonWingullNormal,
    #[serde(rename = "EXTENDED_V0279_POKEMON_PELIPPER")]
    ExtendedV0279PokemonPelipper,
    #[serde(rename = "EXTENDED_V0279_POKEMON_PELIPPER_NORMAL")]
    ExtendedV0279PokemonPelipperNormal,
    #[serde(rename = "EXTENDED_V0280_POKEMON_RALTS")]
    ExtendedV0280PokemonRalts,
    #[serde(rename = "EXTENDED_V0280_POKEMON_RALTS_NORMAL")]
    ExtendedV0280PokemonRaltsNormal,
    #[serde(rename = "EXTENDED_V0281_POKEMON_KIRLIA")]
    ExtendedV0281PokemonKirlia,
    #[serde(rename = "EXTENDED_V0281_POKEMON_KIRLIA_NORMAL")]
    ExtendedV0281PokemonKirliaNormal,
    #[serde(rename = "EXTENDED_V0282_POKEMON_GARDEVOIR")]
    ExtendedV0282PokemonGardevoir,
    #[serde(rename = "EXTENDED_V0282_POKEMON_GARDEVOIR_NORMAL")]
    ExtendedV0282PokemonGardevoirNormal,
    #[serde(rename = "EXTENDED_V0283_POKEMON_SURSKIT")]
    ExtendedV0283PokemonSurskit,
    #[serde(rename = "EXTENDED_V0283_POKEMON_SURSKIT_NORMAL")]
    ExtendedV0283PokemonSurskitNormal,
    #[serde(rename = "EXTENDED_V0284_POKEMON_MASQUERAIN")]
    ExtendedV0284PokemonMasquerain,
    #[serde(rename = "EXTENDED_V0284_POKEMON_MASQUERAIN_NORMAL")]
    ExtendedV0284PokemonMasquerainNormal,
    #[serde(rename = "EXTENDED_V0285_POKEMON_SHROOMISH")]
    ExtendedV0285PokemonShroomish,
    #[serde(rename = "EXTENDED_V0285_POKEMON_SHROOMISH_NORMAL")]
    ExtendedV0285PokemonShroomishNormal,
    #[serde(rename = "EXTENDED_V0286_POKEMON_BRELOOM")]
    ExtendedV0286PokemonBreloom,
    #[serde(rename = "EXTENDED_V0286_POKEMON_BRELOOM_NORMAL")]
    ExtendedV0286PokemonBreloomNormal,
    #[serde(rename = "EXTENDED_V0287_POKEMON_SLAKOTH")]
    ExtendedV0287PokemonSlakoth,
    #[serde(rename = "EXTENDED_V0287_POKEMON_SLAKOTH_NORMAL")]
    ExtendedV0287PokemonSlakothNormal,
    #[serde(rename = "EXTENDED_V0288_POKEMON_VIGOROTH")]
    ExtendedV0288PokemonVigoroth,
    #[serde(rename = "EXTENDED_V0288_POKEMON_VIGOROTH_NORMAL")]
    ExtendedV0288PokemonVigorothNormal,
    #[serde(rename = "EXTENDED_V0289_POKEMON_SLAKING")]
    ExtendedV0289PokemonSlaking,
    #[serde(rename = "EXTENDED_V0289_POKEMON_SLAKING_NORMAL")]
    ExtendedV0289PokemonSlakingNormal,
    #[serde(rename = "EXTENDED_V0290_POKEMON_NINCADA")]
    ExtendedV0290PokemonNincada,
    #[serde(rename = "EXTENDED_V0290_POKEMON_NINCADA_NORMAL")]
    ExtendedV0290PokemonNincadaNormal,
    #[serde(rename = "EXTENDED_V0291_POKEMON_NINJASK")]
    ExtendedV0291PokemonNinjask,
    #[serde(rename = "EXTENDED_V0291_POKEMON_NINJASK_NORMAL")]
    ExtendedV0291PokemonNinjaskNormal,
    #[serde(rename = "EXTENDED_V0292_POKEMON_SHEDINJA")]
    ExtendedV0292PokemonShedinja,
    #[serde(rename = "EXTENDED_V0292_POKEMON_SHEDINJA_NORMAL")]
    ExtendedV0292PokemonShedinjaNormal,
    #[serde(rename = "EXTENDED_V0293_POKEMON_WHISMUR")]
    ExtendedV0293PokemonWhismur,
    #[serde(rename = "EXTENDED_V0293_POKEMON_WHISMUR_NORMAL")]
    ExtendedV0293PokemonWhismurNormal,
    #[serde(rename = "EXTENDED_V0294_POKEMON_LOUDRED")]
    ExtendedV0294PokemonLoudred,
    #[serde(rename = "EXTENDED_V0294_POKEMON_LOUDRED_NORMAL")]
    ExtendedV0294PokemonLoudredNormal,
    #[serde(rename = "EXTENDED_V0295_POKEMON_EXPLOUD")]
    ExtendedV0295PokemonExploud,
    #[serde(rename = "EXTENDED_V0295_POKEMON_EXPLOUD_NORMAL")]
    ExtendedV0295PokemonExploudNormal,
    #[serde(rename = "EXTENDED_V0296_POKEMON_MAKUHITA")]
    ExtendedV0296PokemonMakuhita,
    #[serde(rename = "EXTENDED_V0296_POKEMON_MAKUHITA_NORMAL")]
    ExtendedV0296PokemonMakuhitaNormal,
    #[serde(rename = "EXTENDED_V0297_POKEMON_HARIYAMA")]
    ExtendedV0297PokemonHariyama,
    #[serde(rename = "EXTENDED_V0297_POKEMON_HARIYAMA_NORMAL")]
    ExtendedV0297PokemonHariyamaNormal,
    #[serde(rename = "EXTENDED_V0298_POKEMON_AZURILL")]
    ExtendedV0298PokemonAzurill,
    #[serde(rename = "EXTENDED_V0298_POKEMON_AZURILL_NORMAL")]
    ExtendedV0298PokemonAzurillNormal,
    #[serde(rename = "EXTENDED_V0299_POKEMON_NOSEPASS")]
    ExtendedV0299PokemonNosepass,
    #[serde(rename = "EXTENDED_V0299_POKEMON_NOSEPASS_NORMAL")]
    ExtendedV0299PokemonNosepassNormal,
    #[serde(rename = "EXTENDED_V0300_POKEMON_SKITTY")]
    ExtendedV0300PokemonSkitty,
    #[serde(rename = "EXTENDED_V0300_POKEMON_SKITTY_NORMAL")]
    ExtendedV0300PokemonSkittyNormal,
    #[serde(rename = "EXTENDED_V0301_POKEMON_DELCATTY")]
    ExtendedV0301PokemonDelcatty,
    #[serde(rename = "EXTENDED_V0301_POKEMON_DELCATTY_NORMAL")]
    ExtendedV0301PokemonDelcattyNormal,
    #[serde(rename = "EXTENDED_V0302_POKEMON_SABLEYE")]
    ExtendedV0302PokemonSableye,
    #[serde(rename = "EXTENDED_V0302_POKEMON_SABLEYE_COSTUME_2020")]
    ExtendedV0302PokemonSableyeCostume2020,
    #[serde(rename = "EXTENDED_V0302_POKEMON_SABLEYE_NORMAL")]
    ExtendedV0302PokemonSableyeNormal,
    #[serde(rename = "EXTENDED_V0303_POKEMON_MAWILE")]
    ExtendedV0303PokemonMawile,
    #[serde(rename = "EXTENDED_V0303_POKEMON_MAWILE_NORMAL")]
    ExtendedV0303PokemonMawileNormal,
    #[serde(rename = "EXTENDED_V0304_POKEMON_ARON")]
    ExtendedV0304PokemonAron,
    #[serde(rename = "EXTENDED_V0304_POKEMON_ARON_NORMAL")]
    ExtendedV0304PokemonAronNormal,
    #[serde(rename = "EXTENDED_V0305_POKEMON_LAIRON")]
    ExtendedV0305PokemonLairon,
    #[serde(rename = "EXTENDED_V0305_POKEMON_LAIRON_NORMAL")]
    ExtendedV0305PokemonLaironNormal,
    #[serde(rename = "EXTENDED_V0306_POKEMON_AGGRON")]
    ExtendedV0306PokemonAggron,
    #[serde(rename = "EXTENDED_V0306_POKEMON_AGGRON_NORMAL")]
    ExtendedV0306PokemonAggronNormal,
    #[serde(rename = "EXTENDED_V0307_POKEMON_MEDITITE")]
    ExtendedV0307PokemonMeditite,
    #[serde(rename = "EXTENDED_V0307_POKEMON_MEDITITE_NORMAL")]
    ExtendedV0307PokemonMedititeNormal,
    #[serde(rename = "EXTENDED_V0308_POKEMON_MEDICHAM")]
    ExtendedV0308PokemonMedicham,
    #[serde(rename = "EXTENDED_V0308_POKEMON_MEDICHAM_NORMAL")]
    ExtendedV0308PokemonMedichamNormal,
    #[serde(rename = "EXTENDED_V0309_POKEMON_ELECTRIKE")]
    ExtendedV0309PokemonElectrike,
    #[serde(rename = "EXTENDED_V0309_POKEMON_ELECTRIKE_NORMAL")]
    ExtendedV0309PokemonElectrikeNormal,
    #[serde(rename = "EXTENDED_V0310_POKEMON_MANECTRIC")]
    ExtendedV0310PokemonManectric,
    #[serde(rename = "EXTENDED_V0310_POKEMON_MANECTRIC_NORMAL")]
    ExtendedV0310PokemonManectricNormal,
    #[serde(rename = "EXTENDED_V0311_POKEMON_PLUSLE")]
    ExtendedV0311PokemonPlusle,
    #[serde(rename = "EXTENDED_V0311_POKEMON_PLUSLE_NORMAL")]
    ExtendedV0311PokemonPlusleNormal,
    #[serde(rename = "EXTENDED_V0312_POKEMON_MINUN")]
    ExtendedV0312PokemonMinun,
    #[serde(rename = "EXTENDED_V0312_POKEMON_MINUN_NORMAL")]
    ExtendedV0312PokemonMinunNormal,
    #[serde(rename = "EXTENDED_V0313_POKEMON_VOLBEAT")]
    ExtendedV0313PokemonVolbeat,
    #[serde(rename = "EXTENDED_V0313_POKEMON_VOLBEAT_NORMAL")]
    ExtendedV0313PokemonVolbeatNormal,
    #[serde(rename = "EXTENDED_V0314_POKEMON_ILLUMISE")]
    ExtendedV0314PokemonIllumise,
    #[serde(rename = "EXTENDED_V0314_POKEMON_ILLUMISE_NORMAL")]
    ExtendedV0314PokemonIllumiseNormal,
    #[serde(rename = "EXTENDED_V0315_POKEMON_ROSELIA")]
    ExtendedV0315PokemonRoselia,
    #[serde(rename = "EXTENDED_V0315_POKEMON_ROSELIA_NORMAL")]
    ExtendedV0315PokemonRoseliaNormal,
    #[serde(rename = "EXTENDED_V0316_POKEMON_GULPIN")]
    ExtendedV0316PokemonGulpin,
    #[serde(rename = "EXTENDED_V0316_POKEMON_GULPIN_NORMAL")]
    ExtendedV0316PokemonGulpinNormal,
    #[serde(rename = "EXTENDED_V0317_POKEMON_SWALOT")]
    ExtendedV0317PokemonSwalot,
    #[serde(rename = "EXTENDED_V0317_POKEMON_SWALOT_NORMAL")]
    ExtendedV0317PokemonSwalotNormal,
    #[serde(rename = "EXTENDED_V0318_POKEMON_CARVANHA")]
    ExtendedV0318PokemonCarvanha,
    #[serde(rename = "EXTENDED_V0318_POKEMON_CARVANHA_NORMAL")]
    ExtendedV0318PokemonCarvanhaNormal,
    #[serde(rename = "EXTENDED_V0319_POKEMON_SHARPEDO")]
    ExtendedV0319PokemonSharpedo,
    #[serde(rename = "EXTENDED_V0319_POKEMON_SHARPEDO_NORMAL")]
    ExtendedV0319PokemonSharpedoNormal,
    #[serde(rename = "EXTENDED_V0320_POKEMON_WAILMER")]
    ExtendedV0320PokemonWailmer,
    #[serde(rename = "EXTENDED_V0320_POKEMON_WAILMER_NORMAL")]
    ExtendedV0320PokemonWailmerNormal,
    #[serde(rename = "EXTENDED_V0321_POKEMON_WAILORD")]
    ExtendedV0321PokemonWailord,
    #[serde(rename = "EXTENDED_V0321_POKEMON_WAILORD_NORMAL")]
    ExtendedV0321PokemonWailordNormal,
    #[serde(rename = "EXTENDED_V0322_POKEMON_NUMEL")]
    ExtendedV0322PokemonNumel,
    #[serde(rename = "EXTENDED_V0322_POKEMON_NUMEL_NORMAL")]
    ExtendedV0322PokemonNumelNormal,
    #[serde(rename = "EXTENDED_V0323_POKEMON_CAMERUPT")]
    ExtendedV0323PokemonCamerupt,
    #[serde(rename = "EXTENDED_V0323_POKEMON_CAMERUPT_NORMAL")]
    ExtendedV0323PokemonCameruptNormal,
    #[serde(rename = "EXTENDED_V0324_POKEMON_TORKOAL")]
    ExtendedV0324PokemonTorkoal,
    #[serde(rename = "EXTENDED_V0324_POKEMON_TORKOAL_NORMAL")]
    ExtendedV0324PokemonTorkoalNormal,
    #[serde(rename = "EXTENDED_V0325_POKEMON_SPOINK")]
    ExtendedV0325PokemonSpoink,
    #[serde(rename = "EXTENDED_V0325_POKEMON_SPOINK_NORMAL")]
    ExtendedV0325PokemonSpoinkNormal,
    #[serde(rename = "EXTENDED_V0326_POKEMON_GRUMPIG")]
    ExtendedV0326PokemonGrumpig,
    #[serde(rename = "EXTENDED_V0326_POKEMON_GRUMPIG_NORMAL")]
    ExtendedV0326PokemonGrumpigNormal,
    #[serde(rename = "EXTENDED_V0327_POKEMON_SPINDA")]
    ExtendedV0327PokemonSpinda,
    #[serde(rename = "EXTENDED_V0327_POKEMON_SPINDA_00")]
    ExtendedV0327PokemonSpinda00,
    #[serde(rename = "EXTENDED_V0327_POKEMON_SPINDA_01")]
    ExtendedV0327PokemonSpinda01,
    #[serde(rename = "EXTENDED_V0327_POKEMON_SPINDA_02")]
    ExtendedV0327PokemonSpinda02,
    #[serde(rename = "EXTENDED_V0327_POKEMON_SPINDA_03")]
    ExtendedV0327PokemonSpinda03,
    #[serde(rename = "EXTENDED_V0327_POKEMON_SPINDA_04")]
    ExtendedV0327PokemonSpinda04,
    #[serde(rename = "EXTENDED_V0327_POKEMON_SPINDA_05")]
    ExtendedV0327PokemonSpinda05,
    #[serde(rename = "EXTENDED_V0327_POKEMON_SPINDA_06")]
    ExtendedV0327PokemonSpinda06,
    #[serde(rename = "EXTENDED_V0327_POKEMON_SPINDA_07")]
    ExtendedV0327PokemonSpinda07,
    #[serde(rename = "EXTENDED_V0327_POKEMON_SPINDA_08")]
    ExtendedV0327PokemonSpinda08,
    #[serde(rename = "EXTENDED_V0327_POKEMON_SPINDA_09")]
    ExtendedV0327PokemonSpinda09,
    #[serde(rename = "EXTENDED_V0327_POKEMON_SPINDA_10")]
    ExtendedV0327PokemonSpinda10,
    #[serde(rename = "EXTENDED_V0327_POKEMON_SPINDA_11")]
    ExtendedV0327PokemonSpinda11,
    #[serde(rename = "EXTENDED_V0327_POKEMON_SPINDA_12")]
    ExtendedV0327PokemonSpinda12,
    #[serde(rename = "EXTENDED_V0327_POKEMON_SPINDA_13")]
    ExtendedV0327PokemonSpinda13,
    #[serde(rename = "EXTENDED_V0327_POKEMON_SPINDA_14")]
    ExtendedV0327PokemonSpinda14,
    #[serde(rename = "EXTENDED_V0327_POKEMON_SPINDA_15")]
    ExtendedV0327PokemonSpinda15,
    #[serde(rename = "EXTENDED_V0327_POKEMON_SPINDA_16")]
    ExtendedV0327PokemonSpinda16,
    #[serde(rename = "EXTENDED_V0327_POKEMON_SPINDA_17")]
    ExtendedV0327PokemonSpinda17,
    #[serde(rename = "EXTENDED_V0327_POKEMON_SPINDA_18")]
    ExtendedV0327PokemonSpinda18,
    #[serde(rename = "EXTENDED_V0327_POKEMON_SPINDA_19")]
    ExtendedV0327PokemonSpinda19,
    #[serde(rename = "EXTENDED_V0328_POKEMON_TRAPINCH")]
    ExtendedV0328PokemonTrapinch,
    #[serde(rename = "EXTENDED_V0328_POKEMON_TRAPINCH_NORMAL")]
    ExtendedV0328PokemonTrapinchNormal,
    #[serde(rename = "EXTENDED_V0329_POKEMON_VIBRAVA")]
    ExtendedV0329PokemonVibrava,
    #[serde(rename = "EXTENDED_V0329_POKEMON_VIBRAVA_NORMAL")]
    ExtendedV0329PokemonVibravaNormal,
    #[serde(rename = "EXTENDED_V0330_POKEMON_FLYGON")]
    ExtendedV0330PokemonFlygon,
    #[serde(rename = "EXTENDED_V0330_POKEMON_FLYGON_NORMAL")]
    ExtendedV0330PokemonFlygonNormal,
    #[serde(rename = "EXTENDED_V0331_POKEMON_CACNEA")]
    ExtendedV0331PokemonCacnea,
    #[serde(rename = "EXTENDED_V0331_POKEMON_CACNEA_NORMAL")]
    ExtendedV0331PokemonCacneaNormal,
    #[serde(rename = "EXTENDED_V0332_POKEMON_CACTURNE")]
    ExtendedV0332PokemonCacturne,
    #[serde(rename = "EXTENDED_V0332_POKEMON_CACTURNE_NORMAL")]
    ExtendedV0332PokemonCacturneNormal,
    #[serde(rename = "EXTENDED_V0333_POKEMON_SWABLU")]
    ExtendedV0333PokemonSwablu,
    #[serde(rename = "EXTENDED_V0333_POKEMON_SWABLU_NORMAL")]
    ExtendedV0333PokemonSwabluNormal,
    #[serde(rename = "EXTENDED_V0334_POKEMON_ALTARIA")]
    ExtendedV0334PokemonAltaria,
    #[serde(rename = "EXTENDED_V0334_POKEMON_ALTARIA_NORMAL")]
    ExtendedV0334PokemonAltariaNormal,
    #[serde(rename = "EXTENDED_V0335_POKEMON_ZANGOOSE")]
    ExtendedV0335PokemonZangoose,
    #[serde(rename = "EXTENDED_V0335_POKEMON_ZANGOOSE_NORMAL")]
    ExtendedV0335PokemonZangooseNormal,
    #[serde(rename = "EXTENDED_V0336_POKEMON_SEVIPER")]
    ExtendedV0336PokemonSeviper,
    #[serde(rename = "EXTENDED_V0336_POKEMON_SEVIPER_NORMAL")]
    ExtendedV0336PokemonSeviperNormal,
    #[serde(rename = "EXTENDED_V0337_POKEMON_LUNATONE")]
    ExtendedV0337PokemonLunatone,
    #[serde(rename = "EXTENDED_V0337_POKEMON_LUNATONE_NORMAL")]
    ExtendedV0337PokemonLunatoneNormal,
    #[serde(rename = "EXTENDED_V0338_POKEMON_SOLROCK")]
    ExtendedV0338PokemonSolrock,
    #[serde(rename = "EXTENDED_V0338_POKEMON_SOLROCK_NORMAL")]
    ExtendedV0338PokemonSolrockNormal,
    #[serde(rename = "EXTENDED_V0339_POKEMON_BARBOACH")]
    ExtendedV0339PokemonBarboach,
    #[serde(rename = "EXTENDED_V0339_POKEMON_BARBOACH_NORMAL")]
    ExtendedV0339PokemonBarboachNormal,
    #[serde(rename = "EXTENDED_V0340_POKEMON_WHISCASH")]
    ExtendedV0340PokemonWhiscash,
    #[serde(rename = "EXTENDED_V0340_POKEMON_WHISCASH_NORMAL")]
    ExtendedV0340PokemonWhiscashNormal,
    #[serde(rename = "EXTENDED_V0341_POKEMON_CORPHISH")]
    ExtendedV0341PokemonCorphish,
    #[serde(rename = "EXTENDED_V0341_POKEMON_CORPHISH_NORMAL")]
    ExtendedV0341PokemonCorphishNormal,
    #[serde(rename = "EXTENDED_V0342_POKEMON_CRAWDAUNT")]
    ExtendedV0342PokemonCrawdaunt,
    #[serde(rename = "EXTENDED_V0342_POKEMON_CRAWDAUNT_NORMAL")]
    ExtendedV0342PokemonCrawdauntNormal,
    #[serde(rename = "EXTENDED_V0343_POKEMON_BALTOY")]
    ExtendedV0343PokemonBaltoy,
    #[serde(rename = "EXTENDED_V0343_POKEMON_BALTOY_NORMAL")]
    ExtendedV0343PokemonBaltoyNormal,
    #[serde(rename = "EXTENDED_V0344_POKEMON_CLAYDOL")]
    ExtendedV0344PokemonClaydol,
    #[serde(rename = "EXTENDED_V0344_POKEMON_CLAYDOL_NORMAL")]
    ExtendedV0344PokemonClaydolNormal,
    #[serde(rename = "EXTENDED_V0345_POKEMON_LILEEP")]
    ExtendedV0345PokemonLileep,
    #[serde(rename = "EXTENDED_V0345_POKEMON_LILEEP_NORMAL")]
    ExtendedV0345PokemonLileepNormal,
    #[serde(rename = "EXTENDED_V0346_POKEMON_CRADILY")]
    ExtendedV0346PokemonCradily,
    #[serde(rename = "EXTENDED_V0346_POKEMON_CRADILY_NORMAL")]
    ExtendedV0346PokemonCradilyNormal,
    #[serde(rename = "EXTENDED_V0347_POKEMON_ANORITH")]
    ExtendedV0347PokemonAnorith,
    #[serde(rename = "EXTENDED_V0347_POKEMON_ANORITH_NORMAL")]
    ExtendedV0347PokemonAnorithNormal,
    #[serde(rename = "EXTENDED_V0348_POKEMON_ARMALDO")]
    ExtendedV0348PokemonArmaldo,
    #[serde(rename = "EXTENDED_V0348_POKEMON_ARMALDO_NORMAL")]
    ExtendedV0348PokemonArmaldoNormal,
    #[serde(rename = "EXTENDED_V0349_POKEMON_FEEBAS")]
    ExtendedV0349PokemonFeebas,
    #[serde(rename = "EXTENDED_V0349_POKEMON_FEEBAS_NORMAL")]
    ExtendedV0349PokemonFeebasNormal,
    #[serde(rename = "EXTENDED_V0350_POKEMON_MILOTIC")]
    ExtendedV0350PokemonMilotic,
    #[serde(rename = "EXTENDED_V0350_POKEMON_MILOTIC_NORMAL")]
    ExtendedV0350PokemonMiloticNormal,
    #[serde(rename = "EXTENDED_V0351_POKEMON_CASTFORM")]
    ExtendedV0351PokemonCastform,
    #[serde(rename = "EXTENDED_V0351_POKEMON_CASTFORM_NORMAL")]
    ExtendedV0351PokemonCastformNormal,
    #[serde(rename = "EXTENDED_V0351_POKEMON_CASTFORM_RAINY")]
    ExtendedV0351PokemonCastformRainy,
    #[serde(rename = "EXTENDED_V0351_POKEMON_CASTFORM_SNOWY")]
    ExtendedV0351PokemonCastformSnowy,
    #[serde(rename = "EXTENDED_V0351_POKEMON_CASTFORM_SUNNY")]
    ExtendedV0351PokemonCastformSunny,
    #[serde(rename = "EXTENDED_V0352_POKEMON_KECLEON")]
    ExtendedV0352PokemonKecleon,
    #[serde(rename = "EXTENDED_V0352_POKEMON_KECLEON_NORMAL")]
    ExtendedV0352PokemonKecleonNormal,
    #[serde(rename = "EXTENDED_V0353_POKEMON_SHUPPET")]
    ExtendedV0353PokemonShuppet,
    #[serde(rename = "EXTENDED_V0353_POKEMON_SHUPPET_NORMAL")]
    ExtendedV0353PokemonShuppetNormal,
    #[serde(rename = "EXTENDED_V0354_POKEMON_BANETTE")]
    ExtendedV0354PokemonBanette,
    #[serde(rename = "EXTENDED_V0354_POKEMON_BANETTE_NORMAL")]
    ExtendedV0354PokemonBanetteNormal,
    #[serde(rename = "EXTENDED_V0355_POKEMON_DUSKULL")]
    ExtendedV0355PokemonDuskull,
    #[serde(rename = "EXTENDED_V0355_POKEMON_DUSKULL_NORMAL")]
    ExtendedV0355PokemonDuskullNormal,
    #[serde(rename = "EXTENDED_V0356_POKEMON_DUSCLOPS")]
    ExtendedV0356PokemonDusclops,
    #[serde(rename = "EXTENDED_V0356_POKEMON_DUSCLOPS_NORMAL")]
    ExtendedV0356PokemonDusclopsNormal,
    #[serde(rename = "EXTENDED_V0357_POKEMON_TROPIUS")]
    ExtendedV0357PokemonTropius,
    #[serde(rename = "EXTENDED_V0357_POKEMON_TROPIUS_NORMAL")]
    ExtendedV0357PokemonTropiusNormal,
    #[serde(rename = "EXTENDED_V0358_POKEMON_CHIMECHO")]
    ExtendedV0358PokemonChimecho,
    #[serde(rename = "EXTENDED_V0358_POKEMON_CHIMECHO_NORMAL")]
    ExtendedV0358PokemonChimechoNormal,
    #[serde(rename = "EXTENDED_V0359_POKEMON_ABSOL")]
    ExtendedV0359PokemonAbsol,
    #[serde(rename = "EXTENDED_V0359_POKEMON_ABSOL_NORMAL")]
    ExtendedV0359PokemonAbsolNormal,
    #[serde(rename = "EXTENDED_V0360_POKEMON_WYNAUT")]
    ExtendedV0360PokemonWynaut,
    #[serde(rename = "EXTENDED_V0360_POKEMON_WYNAUT_NORMAL")]
    ExtendedV0360PokemonWynautNormal,
    #[serde(rename = "EXTENDED_V0361_POKEMON_SNORUNT")]
    ExtendedV0361PokemonSnorunt,
    #[serde(rename = "EXTENDED_V0361_POKEMON_SNORUNT_NORMAL")]
    ExtendedV0361PokemonSnoruntNormal,
    #[serde(rename = "EXTENDED_V0362_POKEMON_GLALIE")]
    ExtendedV0362PokemonGlalie,
    #[serde(rename = "EXTENDED_V0362_POKEMON_GLALIE_NORMAL")]
    ExtendedV0362PokemonGlalieNormal,
    #[serde(rename = "EXTENDED_V0363_POKEMON_SPHEAL")]
    ExtendedV0363PokemonSpheal,
    #[serde(rename = "EXTENDED_V0363_POKEMON_SPHEAL_NORMAL")]
    ExtendedV0363PokemonSphealNormal,
    #[serde(rename = "EXTENDED_V0364_POKEMON_SEALEO")]
    ExtendedV0364PokemonSealeo,
    #[serde(rename = "EXTENDED_V0364_POKEMON_SEALEO_NORMAL")]
    ExtendedV0364PokemonSealeoNormal,
    #[serde(rename = "EXTENDED_V0365_POKEMON_WALREIN")]
    ExtendedV0365PokemonWalrein,
    #[serde(rename = "EXTENDED_V0365_POKEMON_WALREIN_NORMAL")]
    ExtendedV0365PokemonWalreinNormal,
    #[serde(rename = "EXTENDED_V0366_POKEMON_CLAMPERL")]
    ExtendedV0366PokemonClamperl,
    #[serde(rename = "EXTENDED_V0366_POKEMON_CLAMPERL_NORMAL")]
    ExtendedV0366PokemonClamperlNormal,
    #[serde(rename = "EXTENDED_V0367_POKEMON_HUNTAIL")]
    ExtendedV0367PokemonHuntail,
    #[serde(rename = "EXTENDED_V0367_POKEMON_HUNTAIL_NORMAL")]
    ExtendedV0367PokemonHuntailNormal,
    #[serde(rename = "EXTENDED_V0368_POKEMON_GOREBYSS")]
    ExtendedV0368PokemonGorebyss,
    #[serde(rename = "EXTENDED_V0368_POKEMON_GOREBYSS_NORMAL")]
    ExtendedV0368PokemonGorebyssNormal,
    #[serde(rename = "EXTENDED_V0369_POKEMON_RELICANTH")]
    ExtendedV0369PokemonRelicanth,
    #[serde(rename = "EXTENDED_V0369_POKEMON_RELICANTH_NORMAL")]
    ExtendedV0369PokemonRelicanthNormal,
    #[serde(rename = "EXTENDED_V0370_POKEMON_LUVDISC")]
    ExtendedV0370PokemonLuvdisc,
    #[serde(rename = "EXTENDED_V0370_POKEMON_LUVDISC_NORMAL")]
    ExtendedV0370PokemonLuvdiscNormal,
    #[serde(rename = "EXTENDED_V0371_POKEMON_BAGON")]
    ExtendedV0371PokemonBagon,
    #[serde(rename = "EXTENDED_V0371_POKEMON_BAGON_NORMAL")]
    ExtendedV0371PokemonBagonNormal,
    #[serde(rename = "EXTENDED_V0372_POKEMON_SHELGON")]
    ExtendedV0372PokemonShelgon,
    #[serde(rename = "EXTENDED_V0372_POKEMON_SHELGON_NORMAL")]
    ExtendedV0372PokemonShelgonNormal,
    #[serde(rename = "EXTENDED_V0373_POKEMON_SALAMENCE")]
    ExtendedV0373PokemonSalamence,
    #[serde(rename = "EXTENDED_V0373_POKEMON_SALAMENCE_NORMAL")]
    ExtendedV0373PokemonSalamenceNormal,
    #[serde(rename = "EXTENDED_V0374_POKEMON_BELDUM")]
    ExtendedV0374PokemonBeldum,
    #[serde(rename = "EXTENDED_V0374_POKEMON_BELDUM_NORMAL")]
    ExtendedV0374PokemonBeldumNormal,
    #[serde(rename = "EXTENDED_V0375_POKEMON_METANG")]
    ExtendedV0375PokemonMetang,
    #[serde(rename = "EXTENDED_V0375_POKEMON_METANG_NORMAL")]
    ExtendedV0375PokemonMetangNormal,
    #[serde(rename = "EXTENDED_V0376_POKEMON_METAGROSS")]
    ExtendedV0376PokemonMetagross,
    #[serde(rename = "EXTENDED_V0376_POKEMON_METAGROSS_NORMAL")]
    ExtendedV0376PokemonMetagrossNormal,
    #[serde(rename = "EXTENDED_V0377_POKEMON_REGIROCK")]
    ExtendedV0377PokemonRegirock,
    #[serde(rename = "EXTENDED_V0377_POKEMON_REGIROCK_NORMAL")]
    ExtendedV0377PokemonRegirockNormal,
    #[serde(rename = "EXTENDED_V0378_POKEMON_REGICE")]
    ExtendedV0378PokemonRegice,
    #[serde(rename = "EXTENDED_V0378_POKEMON_REGICE_NORMAL")]
    ExtendedV0378PokemonRegiceNormal,
    #[serde(rename = "EXTENDED_V0379_POKEMON_REGISTEEL")]
    ExtendedV0379PokemonRegisteel,
    #[serde(rename = "EXTENDED_V0379_POKEMON_REGISTEEL_NORMAL")]
    ExtendedV0379PokemonRegisteelNormal,
    #[serde(rename = "EXTENDED_V0380_POKEMON_LATIAS")]
    ExtendedV0380PokemonLatias,
    #[serde(rename = "EXTENDED_V0380_POKEMON_LATIAS_NORMAL")]
    ExtendedV0380PokemonLatiasNormal,
    #[serde(rename = "EXTENDED_V0380_POKEMON_LATIAS_S")]
    ExtendedV0380PokemonLatiasS,
    #[serde(rename = "EXTENDED_V0381_POKEMON_LATIOS")]
    ExtendedV0381PokemonLatios,
    #[serde(rename = "EXTENDED_V0381_POKEMON_LATIOS_NORMAL")]
    ExtendedV0381PokemonLatiosNormal,
    #[serde(rename = "EXTENDED_V0381_POKEMON_LATIOS_S")]
    ExtendedV0381PokemonLatiosS,
    #[serde(rename = "EXTENDED_V0382_POKEMON_KYOGRE")]
    ExtendedV0382PokemonKyogre,
    #[serde(rename = "EXTENDED_V0382_POKEMON_KYOGRE_NORMAL")]
    ExtendedV0382PokemonKyogreNormal,
    #[serde(rename = "EXTENDED_V0383_POKEMON_GROUDON")]
    ExtendedV0383PokemonGroudon,
    #[serde(rename = "EXTENDED_V0383_POKEMON_GROUDON_NORMAL")]
    ExtendedV0383PokemonGroudonNormal,
    #[serde(rename = "EXTENDED_V0384_POKEMON_RAYQUAZA")]
    ExtendedV0384PokemonRayquaza,
    #[serde(rename = "EXTENDED_V0384_POKEMON_RAYQUAZA_NORMAL")]
    ExtendedV0384PokemonRayquazaNormal,
    #[serde(rename = "EXTENDED_V0385_POKEMON_JIRACHI")]
    ExtendedV0385PokemonJirachi,
    #[serde(rename = "EXTENDED_V0385_POKEMON_JIRACHI_NORMAL")]
    ExtendedV0385PokemonJirachiNormal,
    #[serde(rename = "EXTENDED_V0386_POKEMON_DEOXYS")]
    ExtendedV0386PokemonDeoxys,
    #[serde(rename = "EXTENDED_V0386_POKEMON_DEOXYS_ATTACK")]
    ExtendedV0386PokemonDeoxysAttack,
    #[serde(rename = "EXTENDED_V0386_POKEMON_DEOXYS_DEFENSE")]
    ExtendedV0386PokemonDeoxysDefense,
    #[serde(rename = "EXTENDED_V0386_POKEMON_DEOXYS_NORMAL")]
    ExtendedV0386PokemonDeoxysNormal,
    #[serde(rename = "EXTENDED_V0386_POKEMON_DEOXYS_SPEED")]
    ExtendedV0386PokemonDeoxysSpeed,
    #[serde(rename = "EXTENDED_V0387_POKEMON_TURTWIG")]
    ExtendedV0387PokemonTurtwig,
    #[serde(rename = "EXTENDED_V0387_POKEMON_TURTWIG_NORMAL")]
    ExtendedV0387PokemonTurtwigNormal,
    #[serde(rename = "EXTENDED_V0388_POKEMON_GROTLE")]
    ExtendedV0388PokemonGrotle,
    #[serde(rename = "EXTENDED_V0388_POKEMON_GROTLE_NORMAL")]
    ExtendedV0388PokemonGrotleNormal,
    #[serde(rename = "EXTENDED_V0389_POKEMON_TORTERRA")]
    ExtendedV0389PokemonTorterra,
    #[serde(rename = "EXTENDED_V0389_POKEMON_TORTERRA_NORMAL")]
    ExtendedV0389PokemonTorterraNormal,
    #[serde(rename = "EXTENDED_V0390_POKEMON_CHIMCHAR")]
    ExtendedV0390PokemonChimchar,
    #[serde(rename = "EXTENDED_V0390_POKEMON_CHIMCHAR_NORMAL")]
    ExtendedV0390PokemonChimcharNormal,
    #[serde(rename = "EXTENDED_V0391_POKEMON_MONFERNO")]
    ExtendedV0391PokemonMonferno,
    #[serde(rename = "EXTENDED_V0391_POKEMON_MONFERNO_NORMAL")]
    ExtendedV0391PokemonMonfernoNormal,
    #[serde(rename = "EXTENDED_V0392_POKEMON_INFERNAPE")]
    ExtendedV0392PokemonInfernape,
    #[serde(rename = "EXTENDED_V0392_POKEMON_INFERNAPE_NORMAL")]
    ExtendedV0392PokemonInfernapeNormal,
    #[serde(rename = "EXTENDED_V0393_POKEMON_PIPLUP")]
    ExtendedV0393PokemonPiplup,
    #[serde(rename = "EXTENDED_V0393_POKEMON_PIPLUP_NORMAL")]
    ExtendedV0393PokemonPiplupNormal,
    #[serde(rename = "EXTENDED_V0394_POKEMON_PRINPLUP")]
    ExtendedV0394PokemonPrinplup,
    #[serde(rename = "EXTENDED_V0394_POKEMON_PRINPLUP_NORMAL")]
    ExtendedV0394PokemonPrinplupNormal,
    #[serde(rename = "EXTENDED_V0395_POKEMON_EMPOLEON")]
    ExtendedV0395PokemonEmpoleon,
    #[serde(rename = "EXTENDED_V0395_POKEMON_EMPOLEON_NORMAL")]
    ExtendedV0395PokemonEmpoleonNormal,
    #[serde(rename = "EXTENDED_V0396_POKEMON_STARLY")]
    ExtendedV0396PokemonStarly,
    #[serde(rename = "EXTENDED_V0396_POKEMON_STARLY_NORMAL")]
    ExtendedV0396PokemonStarlyNormal,
    #[serde(rename = "EXTENDED_V0397_POKEMON_STARAVIA")]
    ExtendedV0397PokemonStaravia,
    #[serde(rename = "EXTENDED_V0397_POKEMON_STARAVIA_NORMAL")]
    ExtendedV0397PokemonStaraviaNormal,
    #[serde(rename = "EXTENDED_V0398_POKEMON_STARAPTOR")]
    ExtendedV0398PokemonStaraptor,
    #[serde(rename = "EXTENDED_V0398_POKEMON_STARAPTOR_NORMAL")]
    ExtendedV0398PokemonStaraptorNormal,
    #[serde(rename = "EXTENDED_V0399_POKEMON_BIDOOF")]
    ExtendedV0399PokemonBidoof,
    #[serde(rename = "EXTENDED_V0399_POKEMON_BIDOOF_NORMAL")]
    ExtendedV0399PokemonBidoofNormal,
    #[serde(rename = "EXTENDED_V0400_POKEMON_BIBAREL")]
    ExtendedV0400PokemonBibarel,
    #[serde(rename = "EXTENDED_V0400_POKEMON_BIBAREL_NORMAL")]
    ExtendedV0400PokemonBibarelNormal,
    #[serde(rename = "EXTENDED_V0401_POKEMON_KRICKETOT")]
    ExtendedV0401PokemonKricketot,
    #[serde(rename = "EXTENDED_V0401_POKEMON_KRICKETOT_NORMAL")]
    ExtendedV0401PokemonKricketotNormal,
    #[serde(rename = "EXTENDED_V0402_POKEMON_KRICKETUNE")]
    ExtendedV0402PokemonKricketune,
    #[serde(rename = "EXTENDED_V0402_POKEMON_KRICKETUNE_NORMAL")]
    ExtendedV0402PokemonKricketuneNormal,
    #[serde(rename = "EXTENDED_V0403_POKEMON_SHINX")]
    ExtendedV0403PokemonShinx,
    #[serde(rename = "EXTENDED_V0403_POKEMON_SHINX_NORMAL")]
    ExtendedV0403PokemonShinxNormal,
    #[serde(rename = "EXTENDED_V0404_POKEMON_LUXIO")]
    ExtendedV0404PokemonLuxio,
    #[serde(rename = "EXTENDED_V0404_POKEMON_LUXIO_NORMAL")]
    ExtendedV0404PokemonLuxioNormal,
    #[serde(rename = "EXTENDED_V0405_POKEMON_LUXRAY")]
    ExtendedV0405PokemonLuxray,
    #[serde(rename = "EXTENDED_V0405_POKEMON_LUXRAY_NORMAL")]
    ExtendedV0405PokemonLuxrayNormal,
    #[serde(rename = "EXTENDED_V0406_POKEMON_BUDEW")]
    ExtendedV0406PokemonBudew,
    #[serde(rename = "EXTENDED_V0406_POKEMON_BUDEW_NORMAL")]
    ExtendedV0406PokemonBudewNormal,
    #[serde(rename = "EXTENDED_V0407_POKEMON_ROSERADE")]
    ExtendedV0407PokemonRoserade,
    #[serde(rename = "EXTENDED_V0407_POKEMON_ROSERADE_NORMAL")]
    ExtendedV0407PokemonRoseradeNormal,
    #[serde(rename = "EXTENDED_V0408_POKEMON_CRANIDOS")]
    ExtendedV0408PokemonCranidos,
    #[serde(rename = "EXTENDED_V0408_POKEMON_CRANIDOS_NORMAL")]
    ExtendedV0408PokemonCranidosNormal,
    #[serde(rename = "EXTENDED_V0409_POKEMON_RAMPARDOS")]
    ExtendedV0409PokemonRampardos,
    #[serde(rename = "EXTENDED_V0409_POKEMON_RAMPARDOS_NORMAL")]
    ExtendedV0409PokemonRampardosNormal,
    #[serde(rename = "EXTENDED_V0410_POKEMON_SHIELDON")]
    ExtendedV0410PokemonShieldon,
    #[serde(rename = "EXTENDED_V0410_POKEMON_SHIELDON_NORMAL")]
    ExtendedV0410PokemonShieldonNormal,
    #[serde(rename = "EXTENDED_V0411_POKEMON_BASTIODON")]
    ExtendedV0411PokemonBastiodon,
    #[serde(rename = "EXTENDED_V0411_POKEMON_BASTIODON_NORMAL")]
    ExtendedV0411PokemonBastiodonNormal,
    #[serde(rename = "EXTENDED_V0412_POKEMON_BURMY")]
    ExtendedV0412PokemonBurmy,
    #[serde(rename = "EXTENDED_V0412_POKEMON_BURMY_PLANT")]
    ExtendedV0412PokemonBurmyPlant,
    #[serde(rename = "EXTENDED_V0412_POKEMON_BURMY_SANDY")]
    ExtendedV0412PokemonBurmySandy,
    #[serde(rename = "EXTENDED_V0412_POKEMON_BURMY_TRASH")]
    ExtendedV0412PokemonBurmyTrash,
    #[serde(rename = "EXTENDED_V0413_POKEMON_WORMADAM")]
    ExtendedV0413PokemonWormadam,
    #[serde(rename = "EXTENDED_V0413_POKEMON_WORMADAM_PLANT")]
    ExtendedV0413PokemonWormadamPlant,
    #[serde(rename = "EXTENDED_V0413_POKEMON_WORMADAM_SANDY")]
    ExtendedV0413PokemonWormadamSandy,
    #[serde(rename = "EXTENDED_V0413_POKEMON_WORMADAM_TRASH")]
    ExtendedV0413PokemonWormadamTrash,
    #[serde(rename = "EXTENDED_V0414_POKEMON_MOTHIM")]
    ExtendedV0414PokemonMothim,
    #[serde(rename = "EXTENDED_V0414_POKEMON_MOTHIM_NORMAL")]
    ExtendedV0414PokemonMothimNormal,
    #[serde(rename = "EXTENDED_V0415_POKEMON_COMBEE")]
    ExtendedV0415PokemonCombee,
    #[serde(rename = "EXTENDED_V0415_POKEMON_COMBEE_NORMAL")]
    ExtendedV0415PokemonCombeeNormal,
    #[serde(rename = "EXTENDED_V0416_POKEMON_VESPIQUEN")]
    ExtendedV0416PokemonVespiquen,
    #[serde(rename = "EXTENDED_V0416_POKEMON_VESPIQUEN_NORMAL")]
    ExtendedV0416PokemonVespiquenNormal,
    #[serde(rename = "EXTENDED_V0417_POKEMON_PACHIRISU")]
    ExtendedV0417PokemonPachirisu,
    #[serde(rename = "EXTENDED_V0417_POKEMON_PACHIRISU_NORMAL")]
    ExtendedV0417PokemonPachirisuNormal,
    #[serde(rename = "EXTENDED_V0418_POKEMON_BUIZEL")]
    ExtendedV0418PokemonBuizel,
    #[serde(rename = "EXTENDED_V0418_POKEMON_BUIZEL_NORMAL")]
    ExtendedV0418PokemonBuizelNormal,
    #[serde(rename = "EXTENDED_V0419_POKEMON_FLOATZEL")]
    ExtendedV0419PokemonFloatzel,
    #[serde(rename = "EXTENDED_V0419_POKEMON_FLOATZEL_NORMAL")]
    ExtendedV0419PokemonFloatzelNormal,
    #[serde(rename = "EXTENDED_V0420_POKEMON_CHERUBI")]
    ExtendedV0420PokemonCherubi,
    #[serde(rename = "EXTENDED_V0420_POKEMON_CHERUBI_NORMAL")]
    ExtendedV0420PokemonCherubiNormal,
    #[serde(rename = "EXTENDED_V0421_POKEMON_CHERRIM")]
    ExtendedV0421PokemonCherrim,
    #[serde(rename = "EXTENDED_V0421_POKEMON_CHERRIM_OVERCAST")]
    ExtendedV0421PokemonCherrimOvercast,
    #[serde(rename = "EXTENDED_V0421_POKEMON_CHERRIM_SUNNY")]
    ExtendedV0421PokemonCherrimSunny,
    #[serde(rename = "EXTENDED_V0422_POKEMON_SHELLOS")]
    ExtendedV0422PokemonShellos,
    #[serde(rename = "EXTENDED_V0422_POKEMON_SHELLOS_EAST_SEA")]
    ExtendedV0422PokemonShellosEastSea,
    #[serde(rename = "EXTENDED_V0422_POKEMON_SHELLOS_WEST_SEA")]
    ExtendedV0422PokemonShellosWestSea,
    #[serde(rename = "EXTENDED_V0423_POKEMON_GASTRODON")]
    ExtendedV0423PokemonGastrodon,
    #[serde(rename = "EXTENDED_V0423_POKEMON_GASTRODON_EAST_SEA")]
    ExtendedV0423PokemonGastrodonEastSea,
    #[serde(rename = "EXTENDED_V0423_POKEMON_GASTRODON_WEST_SEA")]
    ExtendedV0423PokemonGastrodonWestSea,
    #[serde(rename = "EXTENDED_V0424_POKEMON_AMBIPOM")]
    ExtendedV0424PokemonAmbipom,
    #[serde(rename = "EXTENDED_V0424_POKEMON_AMBIPOM_NORMAL")]
    ExtendedV0424PokemonAmbipomNormal,
    #[serde(rename = "EXTENDED_V0425_POKEMON_DRIFLOON")]
    ExtendedV0425PokemonDrifloon,
    #[serde(rename = "EXTENDED_V0425_POKEMON_DRIFLOON_NORMAL")]
    ExtendedV0425PokemonDrifloonNormal,
    #[serde(rename = "EXTENDED_V0426_POKEMON_DRIFBLIM")]
    ExtendedV0426PokemonDrifblim,
    #[serde(rename = "EXTENDED_V0426_POKEMON_DRIFBLIM_NORMAL")]
    ExtendedV0426PokemonDrifblimNormal,
    #[serde(rename = "EXTENDED_V0427_POKEMON_BUNEARY")]
    ExtendedV0427PokemonBuneary,
    #[serde(rename = "EXTENDED_V0427_POKEMON_BUNEARY_NORMAL")]
    ExtendedV0427PokemonBunearyNormal,
    #[serde(rename = "EXTENDED_V0428_POKEMON_LOPUNNY")]
    ExtendedV0428PokemonLopunny,
    #[serde(rename = "EXTENDED_V0428_POKEMON_LOPUNNY_NORMAL")]
    ExtendedV0428PokemonLopunnyNormal,
    #[serde(rename = "EXTENDED_V0429_POKEMON_MISMAGIUS")]
    ExtendedV0429PokemonMismagius,
    #[serde(rename = "EXTENDED_V0429_POKEMON_MISMAGIUS_NORMAL")]
    ExtendedV0429PokemonMismagiusNormal,
    #[serde(rename = "EXTENDED_V0430_POKEMON_HONCHKROW")]
    ExtendedV0430PokemonHonchkrow,
    #[serde(rename = "EXTENDED_V0430_POKEMON_HONCHKROW_NORMAL")]
    ExtendedV0430PokemonHonchkrowNormal,
    #[serde(rename = "EXTENDED_V0431_POKEMON_GLAMEOW")]
    ExtendedV0431PokemonGlameow,
    #[serde(rename = "EXTENDED_V0431_POKEMON_GLAMEOW_NORMAL")]
    ExtendedV0431PokemonGlameowNormal,
    #[serde(rename = "EXTENDED_V0432_POKEMON_PURUGLY")]
    ExtendedV0432PokemonPurugly,
    #[serde(rename = "EXTENDED_V0432_POKEMON_PURUGLY_NORMAL")]
    ExtendedV0432PokemonPuruglyNormal,
    #[serde(rename = "EXTENDED_V0433_POKEMON_CHINGLING")]
    ExtendedV0433PokemonChingling,
    #[serde(rename = "EXTENDED_V0433_POKEMON_CHINGLING_NORMAL")]
    ExtendedV0433PokemonChinglingNormal,
    #[serde(rename = "EXTENDED_V0434_POKEMON_STUNKY")]
    ExtendedV0434PokemonStunky,
    #[serde(rename = "EXTENDED_V0434_POKEMON_STUNKY_NORMAL")]
    ExtendedV0434PokemonStunkyNormal,
    #[serde(rename = "EXTENDED_V0435_POKEMON_SKUNTANK")]
    ExtendedV0435PokemonSkuntank,
    #[serde(rename = "EXTENDED_V0435_POKEMON_SKUNTANK_NORMAL")]
    ExtendedV0435PokemonSkuntankNormal,
    #[serde(rename = "EXTENDED_V0436_POKEMON_BRONZOR")]
    ExtendedV0436PokemonBronzor,
    #[serde(rename = "EXTENDED_V0436_POKEMON_BRONZOR_NORMAL")]
    ExtendedV0436PokemonBronzorNormal,
    #[serde(rename = "EXTENDED_V0437_POKEMON_BRONZONG")]
    ExtendedV0437PokemonBronzong,
    #[serde(rename = "EXTENDED_V0437_POKEMON_BRONZONG_NORMAL")]
    ExtendedV0437PokemonBronzongNormal,
    #[serde(rename = "EXTENDED_V0438_POKEMON_BONSLY")]
    ExtendedV0438PokemonBonsly,
    #[serde(rename = "EXTENDED_V0438_POKEMON_BONSLY_NORMAL")]
    ExtendedV0438PokemonBonslyNormal,
    #[serde(rename = "EXTENDED_V0439_POKEMON_MIME_JR")]
    ExtendedV0439PokemonMimeJr,
    #[serde(rename = "EXTENDED_V0439_POKEMON_MIME_JR_NORMAL")]
    ExtendedV0439PokemonMimeJrNormal,
    #[serde(rename = "EXTENDED_V0440_POKEMON_HAPPINY")]
    ExtendedV0440PokemonHappiny,
    #[serde(rename = "EXTENDED_V0440_POKEMON_HAPPINY_NORMAL")]
    ExtendedV0440PokemonHappinyNormal,
    #[serde(rename = "EXTENDED_V0441_POKEMON_CHATOT")]
    ExtendedV0441PokemonChatot,
    #[serde(rename = "EXTENDED_V0441_POKEMON_CHATOT_NORMAL")]
    ExtendedV0441PokemonChatotNormal,
    #[serde(rename = "EXTENDED_V0442_POKEMON_SPIRITOMB")]
    ExtendedV0442PokemonSpiritomb,
    #[serde(rename = "EXTENDED_V0442_POKEMON_SPIRITOMB_NORMAL")]
    ExtendedV0442PokemonSpiritombNormal,
    #[serde(rename = "EXTENDED_V0443_POKEMON_GIBLE")]
    ExtendedV0443PokemonGible,
    #[serde(rename = "EXTENDED_V0443_POKEMON_GIBLE_NORMAL")]
    ExtendedV0443PokemonGibleNormal,
    #[serde(rename = "EXTENDED_V0444_POKEMON_GABITE")]
    ExtendedV0444PokemonGabite,
    #[serde(rename = "EXTENDED_V0444_POKEMON_GABITE_NORMAL")]
    ExtendedV0444PokemonGabiteNormal,
    #[serde(rename = "EXTENDED_V0445_POKEMON_GARCHOMP")]
    ExtendedV0445PokemonGarchomp,
    #[serde(rename = "EXTENDED_V0445_POKEMON_GARCHOMP_NORMAL")]
    ExtendedV0445PokemonGarchompNormal,
    #[serde(rename = "EXTENDED_V0446_POKEMON_MUNCHLAX")]
    ExtendedV0446PokemonMunchlax,
    #[serde(rename = "EXTENDED_V0446_POKEMON_MUNCHLAX_NORMAL")]
    ExtendedV0446PokemonMunchlaxNormal,
    #[serde(rename = "EXTENDED_V0447_POKEMON_RIOLU")]
    ExtendedV0447PokemonRiolu,
    #[serde(rename = "EXTENDED_V0447_POKEMON_RIOLU_NORMAL")]
    ExtendedV0447PokemonRioluNormal,
    #[serde(rename = "EXTENDED_V0448_POKEMON_LUCARIO")]
    ExtendedV0448PokemonLucario,
    #[serde(rename = "EXTENDED_V0448_POKEMON_LUCARIO_NORMAL")]
    ExtendedV0448PokemonLucarioNormal,
    #[serde(rename = "EXTENDED_V0449_POKEMON_HIPPOPOTAS")]
    ExtendedV0449PokemonHippopotas,
    #[serde(rename = "EXTENDED_V0449_POKEMON_HIPPOPOTAS_NORMAL")]
    ExtendedV0449PokemonHippopotasNormal,
    #[serde(rename = "EXTENDED_V0450_POKEMON_HIPPOWDON")]
    ExtendedV0450PokemonHippowdon,
    #[serde(rename = "EXTENDED_V0450_POKEMON_HIPPOWDON_NORMAL")]
    ExtendedV0450PokemonHippowdonNormal,
    #[serde(rename = "EXTENDED_V0451_POKEMON_SKORUPI")]
    ExtendedV0451PokemonSkorupi,
    #[serde(rename = "EXTENDED_V0451_POKEMON_SKORUPI_NORMAL")]
    ExtendedV0451PokemonSkorupiNormal,
    #[serde(rename = "EXTENDED_V0452_POKEMON_DRAPION")]
    ExtendedV0452PokemonDrapion,
    #[serde(rename = "EXTENDED_V0452_POKEMON_DRAPION_NORMAL")]
    ExtendedV0452PokemonDrapionNormal,
    #[serde(rename = "EXTENDED_V0453_POKEMON_CROAGUNK")]
    ExtendedV0453PokemonCroagunk,
    #[serde(rename = "EXTENDED_V0453_POKEMON_CROAGUNK_NORMAL")]
    ExtendedV0453PokemonCroagunkNormal,
    #[serde(rename = "EXTENDED_V0454_POKEMON_TOXICROAK")]
    ExtendedV0454PokemonToxicroak,
    #[serde(rename = "EXTENDED_V0454_POKEMON_TOXICROAK_NORMAL")]
    ExtendedV0454PokemonToxicroakNormal,
    #[serde(rename = "EXTENDED_V0455_POKEMON_CARNIVINE")]
    ExtendedV0455PokemonCarnivine,
    #[serde(rename = "EXTENDED_V0455_POKEMON_CARNIVINE_NORMAL")]
    ExtendedV0455PokemonCarnivineNormal,
    #[serde(rename = "EXTENDED_V0456_POKEMON_FINNEON")]
    ExtendedV0456PokemonFinneon,
    #[serde(rename = "EXTENDED_V0456_POKEMON_FINNEON_NORMAL")]
    ExtendedV0456PokemonFinneonNormal,
    #[serde(rename = "EXTENDED_V0457_POKEMON_LUMINEON")]
    ExtendedV0457PokemonLumineon,
    #[serde(rename = "EXTENDED_V0457_POKEMON_LUMINEON_NORMAL")]
    ExtendedV0457PokemonLumineonNormal,
    #[serde(rename = "EXTENDED_V0458_POKEMON_MANTYKE")]
    ExtendedV0458PokemonMantyke,
    #[serde(rename = "EXTENDED_V0458_POKEMON_MANTYKE_NORMAL")]
    ExtendedV0458PokemonMantykeNormal,
    #[serde(rename = "EXTENDED_V0459_POKEMON_SNOVER")]
    ExtendedV0459PokemonSnover,
    #[serde(rename = "EXTENDED_V0459_POKEMON_SNOVER_NORMAL")]
    ExtendedV0459PokemonSnoverNormal,
    #[serde(rename = "EXTENDED_V0460_POKEMON_ABOMASNOW")]
    ExtendedV0460PokemonAbomasnow,
    #[serde(rename = "EXTENDED_V0460_POKEMON_ABOMASNOW_NORMAL")]
    ExtendedV0460PokemonAbomasnowNormal,
    #[serde(rename = "EXTENDED_V0461_POKEMON_WEAVILE")]
    ExtendedV0461PokemonWeavile,
    #[serde(rename = "EXTENDED_V0461_POKEMON_WEAVILE_NORMAL")]
    ExtendedV0461PokemonWeavileNormal,
    #[serde(rename = "EXTENDED_V0462_POKEMON_MAGNEZONE")]
    ExtendedV0462PokemonMagnezone,
    #[serde(rename = "EXTENDED_V0462_POKEMON_MAGNEZONE_NORMAL")]
    ExtendedV0462PokemonMagnezoneNormal,
    #[serde(rename = "EXTENDED_V0463_POKEMON_LICKILICKY")]
    ExtendedV0463PokemonLickilicky,
    #[serde(rename = "EXTENDED_V0463_POKEMON_LICKILICKY_NORMAL")]
    ExtendedV0463PokemonLickilickyNormal,
    #[serde(rename = "EXTENDED_V0464_POKEMON_RHYPERIOR")]
    ExtendedV0464PokemonRhyperior,
    #[serde(rename = "EXTENDED_V0464_POKEMON_RHYPERIOR_NORMAL")]
    ExtendedV0464PokemonRhyperiorNormal,
    #[serde(rename = "EXTENDED_V0465_POKEMON_TANGROWTH")]
    ExtendedV0465PokemonTangrowth,
    #[serde(rename = "EXTENDED_V0465_POKEMON_TANGROWTH_NORMAL")]
    ExtendedV0465PokemonTangrowthNormal,
    #[serde(rename = "EXTENDED_V0465_POKEMON_TANGROWTH_WINTER_2026_01")]
    ExtendedV0465PokemonTangrowthWinter202601,
    #[serde(rename = "EXTENDED_V0466_POKEMON_ELECTIVIRE")]
    ExtendedV0466PokemonElectivire,
    #[serde(rename = "EXTENDED_V0466_POKEMON_ELECTIVIRE_NORMAL")]
    ExtendedV0466PokemonElectivireNormal,
    #[serde(rename = "EXTENDED_V0467_POKEMON_MAGMORTAR")]
    ExtendedV0467PokemonMagmortar,
    #[serde(rename = "EXTENDED_V0467_POKEMON_MAGMORTAR_NORMAL")]
    ExtendedV0467PokemonMagmortarNormal,
    #[serde(rename = "EXTENDED_V0468_POKEMON_TOGEKISS")]
    ExtendedV0468PokemonTogekiss,
    #[serde(rename = "EXTENDED_V0468_POKEMON_TOGEKISS_NORMAL")]
    ExtendedV0468PokemonTogekissNormal,
    #[serde(rename = "EXTENDED_V0469_POKEMON_YANMEGA")]
    ExtendedV0469PokemonYanmega,
    #[serde(rename = "EXTENDED_V0469_POKEMON_YANMEGA_NORMAL")]
    ExtendedV0469PokemonYanmegaNormal,
    #[serde(rename = "EXTENDED_V0470_POKEMON_LEAFEON")]
    ExtendedV0470PokemonLeafeon,
    #[serde(rename = "EXTENDED_V0470_POKEMON_LEAFEON_NORMAL")]
    ExtendedV0470PokemonLeafeonNormal,
    #[serde(rename = "EXTENDED_V0471_POKEMON_GLACEON")]
    ExtendedV0471PokemonGlaceon,
    #[serde(rename = "EXTENDED_V0471_POKEMON_GLACEON_NORMAL")]
    ExtendedV0471PokemonGlaceonNormal,
    #[serde(rename = "EXTENDED_V0472_POKEMON_GLISCOR")]
    ExtendedV0472PokemonGliscor,
    #[serde(rename = "EXTENDED_V0472_POKEMON_GLISCOR_NORMAL")]
    ExtendedV0472PokemonGliscorNormal,
    #[serde(rename = "EXTENDED_V0473_POKEMON_MAMOSWINE")]
    ExtendedV0473PokemonMamoswine,
    #[serde(rename = "EXTENDED_V0473_POKEMON_MAMOSWINE_NORMAL")]
    ExtendedV0473PokemonMamoswineNormal,
    #[serde(rename = "EXTENDED_V0474_POKEMON_PORYGON_Z")]
    ExtendedV0474PokemonPorygonZ,
    #[serde(rename = "EXTENDED_V0474_POKEMON_PORYGON_Z_NORMAL")]
    ExtendedV0474PokemonPorygonZNormal,
    #[serde(rename = "EXTENDED_V0475_POKEMON_GALLADE")]
    ExtendedV0475PokemonGallade,
    #[serde(rename = "EXTENDED_V0475_POKEMON_GALLADE_NORMAL")]
    ExtendedV0475PokemonGalladeNormal,
    #[serde(rename = "EXTENDED_V0476_POKEMON_PROBOPASS")]
    ExtendedV0476PokemonProbopass,
    #[serde(rename = "EXTENDED_V0476_POKEMON_PROBOPASS_NORMAL")]
    ExtendedV0476PokemonProbopassNormal,
    #[serde(rename = "EXTENDED_V0477_POKEMON_DUSKNOIR")]
    ExtendedV0477PokemonDusknoir,
    #[serde(rename = "EXTENDED_V0477_POKEMON_DUSKNOIR_NORMAL")]
    ExtendedV0477PokemonDusknoirNormal,
    #[serde(rename = "EXTENDED_V0478_POKEMON_FROSLASS")]
    ExtendedV0478PokemonFroslass,
    #[serde(rename = "EXTENDED_V0478_POKEMON_FROSLASS_NORMAL")]
    ExtendedV0478PokemonFroslassNormal,
    #[serde(rename = "EXTENDED_V0479_POKEMON_ROTOM")]
    ExtendedV0479PokemonRotom,
    #[serde(rename = "EXTENDED_V0479_POKEMON_ROTOM_FAN")]
    ExtendedV0479PokemonRotomFan,
    #[serde(rename = "EXTENDED_V0479_POKEMON_ROTOM_FROST")]
    ExtendedV0479PokemonRotomFrost,
    #[serde(rename = "EXTENDED_V0479_POKEMON_ROTOM_HEAT")]
    ExtendedV0479PokemonRotomHeat,
    #[serde(rename = "EXTENDED_V0479_POKEMON_ROTOM_MOW")]
    ExtendedV0479PokemonRotomMow,
    #[serde(rename = "EXTENDED_V0479_POKEMON_ROTOM_NORMAL")]
    ExtendedV0479PokemonRotomNormal,
    #[serde(rename = "EXTENDED_V0479_POKEMON_ROTOM_WASH")]
    ExtendedV0479PokemonRotomWash,
    #[serde(rename = "EXTENDED_V0480_POKEMON_UXIE")]
    ExtendedV0480PokemonUxie,
    #[serde(rename = "EXTENDED_V0480_POKEMON_UXIE_NORMAL")]
    ExtendedV0480PokemonUxieNormal,
    #[serde(rename = "EXTENDED_V0481_POKEMON_MESPRIT")]
    ExtendedV0481PokemonMesprit,
    #[serde(rename = "EXTENDED_V0481_POKEMON_MESPRIT_NORMAL")]
    ExtendedV0481PokemonMespritNormal,
    #[serde(rename = "EXTENDED_V0482_POKEMON_AZELF")]
    ExtendedV0482PokemonAzelf,
    #[serde(rename = "EXTENDED_V0482_POKEMON_AZELF_NORMAL")]
    ExtendedV0482PokemonAzelfNormal,
    #[serde(rename = "EXTENDED_V0483_POKEMON_DIALGA")]
    ExtendedV0483PokemonDialga,
    #[serde(rename = "EXTENDED_V0483_POKEMON_DIALGA_NORMAL")]
    ExtendedV0483PokemonDialgaNormal,
    #[serde(rename = "EXTENDED_V0483_POKEMON_DIALGA_ORIGIN")]
    ExtendedV0483PokemonDialgaOrigin,
    #[serde(rename = "EXTENDED_V0484_POKEMON_PALKIA")]
    ExtendedV0484PokemonPalkia,
    #[serde(rename = "EXTENDED_V0484_POKEMON_PALKIA_NORMAL")]
    ExtendedV0484PokemonPalkiaNormal,
    #[serde(rename = "EXTENDED_V0484_POKEMON_PALKIA_ORIGIN")]
    ExtendedV0484PokemonPalkiaOrigin,
    #[serde(rename = "EXTENDED_V0485_POKEMON_HEATRAN")]
    ExtendedV0485PokemonHeatran,
    #[serde(rename = "EXTENDED_V0485_POKEMON_HEATRAN_NORMAL")]
    ExtendedV0485PokemonHeatranNormal,
    #[serde(rename = "EXTENDED_V0486_POKEMON_REGIGIGAS")]
    ExtendedV0486PokemonRegigigas,
    #[serde(rename = "EXTENDED_V0486_POKEMON_REGIGIGAS_NORMAL")]
    ExtendedV0486PokemonRegigigasNormal,
    #[serde(rename = "EXTENDED_V0487_POKEMON_GIRATINA")]
    ExtendedV0487PokemonGiratina,
    #[serde(rename = "EXTENDED_V0487_POKEMON_GIRATINA_ALTERED")]
    ExtendedV0487PokemonGiratinaAltered,
    #[serde(rename = "EXTENDED_V0487_POKEMON_GIRATINA_ORIGIN")]
    ExtendedV0487PokemonGiratinaOrigin,
    #[serde(rename = "EXTENDED_V0488_POKEMON_CRESSELIA")]
    ExtendedV0488PokemonCresselia,
    #[serde(rename = "EXTENDED_V0488_POKEMON_CRESSELIA_NORMAL")]
    ExtendedV0488PokemonCresseliaNormal,
    #[serde(rename = "EXTENDED_V0489_POKEMON_PHIONE")]
    ExtendedV0489PokemonPhione,
    #[serde(rename = "EXTENDED_V0489_POKEMON_PHIONE_NORMAL")]
    ExtendedV0489PokemonPhioneNormal,
    #[serde(rename = "EXTENDED_V0490_POKEMON_MANAPHY")]
    ExtendedV0490PokemonManaphy,
    #[serde(rename = "EXTENDED_V0490_POKEMON_MANAPHY_NORMAL")]
    ExtendedV0490PokemonManaphyNormal,
    #[serde(rename = "EXTENDED_V0491_POKEMON_DARKRAI")]
    ExtendedV0491PokemonDarkrai,
    #[serde(rename = "EXTENDED_V0491_POKEMON_DARKRAI_NORMAL")]
    ExtendedV0491PokemonDarkraiNormal,
    #[serde(rename = "EXTENDED_V0492_POKEMON_SHAYMIN")]
    ExtendedV0492PokemonShaymin,
    #[serde(rename = "EXTENDED_V0492_POKEMON_SHAYMIN_LAND")]
    ExtendedV0492PokemonShayminLand,
    #[serde(rename = "EXTENDED_V0492_POKEMON_SHAYMIN_SKY")]
    ExtendedV0492PokemonShayminSky,
    #[serde(rename = "EXTENDED_V0493_POKEMON_ARCEUS")]
    ExtendedV0493PokemonArceus,
    #[serde(rename = "EXTENDED_V0493_POKEMON_ARCEUS_BUG")]
    ExtendedV0493PokemonArceusBug,
    #[serde(rename = "EXTENDED_V0493_POKEMON_ARCEUS_DARK")]
    ExtendedV0493PokemonArceusDark,
    #[serde(rename = "EXTENDED_V0493_POKEMON_ARCEUS_DRAGON")]
    ExtendedV0493PokemonArceusDragon,
    #[serde(rename = "EXTENDED_V0493_POKEMON_ARCEUS_ELECTRIC")]
    ExtendedV0493PokemonArceusElectric,
    #[serde(rename = "EXTENDED_V0493_POKEMON_ARCEUS_FAIRY")]
    ExtendedV0493PokemonArceusFairy,
    #[serde(rename = "EXTENDED_V0493_POKEMON_ARCEUS_FIGHTING")]
    ExtendedV0493PokemonArceusFighting,
    #[serde(rename = "EXTENDED_V0493_POKEMON_ARCEUS_FIRE")]
    ExtendedV0493PokemonArceusFire,
    #[serde(rename = "EXTENDED_V0493_POKEMON_ARCEUS_FLYING")]
    ExtendedV0493PokemonArceusFlying,
    #[serde(rename = "EXTENDED_V0493_POKEMON_ARCEUS_GHOST")]
    ExtendedV0493PokemonArceusGhost,
    #[serde(rename = "EXTENDED_V0493_POKEMON_ARCEUS_GRASS")]
    ExtendedV0493PokemonArceusGrass,
    #[serde(rename = "EXTENDED_V0493_POKEMON_ARCEUS_GROUND")]
    ExtendedV0493PokemonArceusGround,
    #[serde(rename = "EXTENDED_V0493_POKEMON_ARCEUS_ICE")]
    ExtendedV0493PokemonArceusIce,
    #[serde(rename = "EXTENDED_V0493_POKEMON_ARCEUS_NORMAL")]
    ExtendedV0493PokemonArceusNormal,
    #[serde(rename = "EXTENDED_V0493_POKEMON_ARCEUS_POISON")]
    ExtendedV0493PokemonArceusPoison,
    #[serde(rename = "EXTENDED_V0493_POKEMON_ARCEUS_PSYCHIC")]
    ExtendedV0493PokemonArceusPsychic,
    #[serde(rename = "EXTENDED_V0493_POKEMON_ARCEUS_ROCK")]
    ExtendedV0493PokemonArceusRock,
    #[serde(rename = "EXTENDED_V0493_POKEMON_ARCEUS_STEEL")]
    ExtendedV0493PokemonArceusSteel,
    #[serde(rename = "EXTENDED_V0493_POKEMON_ARCEUS_WATER")]
    ExtendedV0493PokemonArceusWater,
    #[serde(rename = "EXTENDED_V0494_POKEMON_VICTINI")]
    ExtendedV0494PokemonVictini,
    #[serde(rename = "EXTENDED_V0494_POKEMON_VICTINI_NORMAL")]
    ExtendedV0494PokemonVictiniNormal,
    #[serde(rename = "EXTENDED_V0495_POKEMON_SNIVY")]
    ExtendedV0495PokemonSnivy,
    #[serde(rename = "EXTENDED_V0495_POKEMON_SNIVY_NORMAL")]
    ExtendedV0495PokemonSnivyNormal,
    #[serde(rename = "EXTENDED_V0496_POKEMON_SERVINE")]
    ExtendedV0496PokemonServine,
    #[serde(rename = "EXTENDED_V0496_POKEMON_SERVINE_NORMAL")]
    ExtendedV0496PokemonServineNormal,
    #[serde(rename = "EXTENDED_V0497_POKEMON_SERPERIOR")]
    ExtendedV0497PokemonSerperior,
    #[serde(rename = "EXTENDED_V0497_POKEMON_SERPERIOR_NORMAL")]
    ExtendedV0497PokemonSerperiorNormal,
    #[serde(rename = "EXTENDED_V0498_POKEMON_TEPIG")]
    ExtendedV0498PokemonTepig,
    #[serde(rename = "EXTENDED_V0498_POKEMON_TEPIG_NORMAL")]
    ExtendedV0498PokemonTepigNormal,
    #[serde(rename = "EXTENDED_V0499_POKEMON_PIGNITE")]
    ExtendedV0499PokemonPignite,
    #[serde(rename = "EXTENDED_V0499_POKEMON_PIGNITE_NORMAL")]
    ExtendedV0499PokemonPigniteNormal,
    #[serde(rename = "EXTENDED_V0500_POKEMON_EMBOAR")]
    ExtendedV0500PokemonEmboar,
    #[serde(rename = "EXTENDED_V0500_POKEMON_EMBOAR_NORMAL")]
    ExtendedV0500PokemonEmboarNormal,
    #[serde(rename = "EXTENDED_V0501_POKEMON_OSHAWOTT")]
    ExtendedV0501PokemonOshawott,
    #[serde(rename = "EXTENDED_V0501_POKEMON_OSHAWOTT_NORMAL")]
    ExtendedV0501PokemonOshawottNormal,
    #[serde(rename = "EXTENDED_V0502_POKEMON_DEWOTT")]
    ExtendedV0502PokemonDewott,
    #[serde(rename = "EXTENDED_V0502_POKEMON_DEWOTT_NORMAL")]
    ExtendedV0502PokemonDewottNormal,
    #[serde(rename = "EXTENDED_V0503_POKEMON_SAMUROTT")]
    ExtendedV0503PokemonSamurott,
    #[serde(rename = "EXTENDED_V0503_POKEMON_SAMUROTT_HISUIAN")]
    ExtendedV0503PokemonSamurottHisuian,
    #[serde(rename = "EXTENDED_V0503_POKEMON_SAMUROTT_NORMAL")]
    ExtendedV0503PokemonSamurottNormal,
    #[serde(rename = "EXTENDED_V0504_POKEMON_PATRAT")]
    ExtendedV0504PokemonPatrat,
    #[serde(rename = "EXTENDED_V0504_POKEMON_PATRAT_NORMAL")]
    ExtendedV0504PokemonPatratNormal,
    #[serde(rename = "EXTENDED_V0505_POKEMON_WATCHOG")]
    ExtendedV0505PokemonWatchog,
    #[serde(rename = "EXTENDED_V0505_POKEMON_WATCHOG_NORMAL")]
    ExtendedV0505PokemonWatchogNormal,
    #[serde(rename = "EXTENDED_V0506_POKEMON_LILLIPUP")]
    ExtendedV0506PokemonLillipup,
    #[serde(rename = "EXTENDED_V0506_POKEMON_LILLIPUP_NORMAL")]
    ExtendedV0506PokemonLillipupNormal,
    #[serde(rename = "EXTENDED_V0507_POKEMON_HERDIER")]
    ExtendedV0507PokemonHerdier,
    #[serde(rename = "EXTENDED_V0507_POKEMON_HERDIER_NORMAL")]
    ExtendedV0507PokemonHerdierNormal,
    #[serde(rename = "EXTENDED_V0508_POKEMON_STOUTLAND")]
    ExtendedV0508PokemonStoutland,
    #[serde(rename = "EXTENDED_V0508_POKEMON_STOUTLAND_NORMAL")]
    ExtendedV0508PokemonStoutlandNormal,
    #[serde(rename = "EXTENDED_V0509_POKEMON_PURRLOIN")]
    ExtendedV0509PokemonPurrloin,
    #[serde(rename = "EXTENDED_V0509_POKEMON_PURRLOIN_NORMAL")]
    ExtendedV0509PokemonPurrloinNormal,
    #[serde(rename = "EXTENDED_V0510_POKEMON_LIEPARD")]
    ExtendedV0510PokemonLiepard,
    #[serde(rename = "EXTENDED_V0510_POKEMON_LIEPARD_NORMAL")]
    ExtendedV0510PokemonLiepardNormal,
    #[serde(rename = "EXTENDED_V0511_POKEMON_PANSAGE")]
    ExtendedV0511PokemonPansage,
    #[serde(rename = "EXTENDED_V0511_POKEMON_PANSAGE_NORMAL")]
    ExtendedV0511PokemonPansageNormal,
    #[serde(rename = "EXTENDED_V0512_POKEMON_SIMISAGE")]
    ExtendedV0512PokemonSimisage,
    #[serde(rename = "EXTENDED_V0512_POKEMON_SIMISAGE_NORMAL")]
    ExtendedV0512PokemonSimisageNormal,
    #[serde(rename = "EXTENDED_V0513_POKEMON_PANSEAR")]
    ExtendedV0513PokemonPansear,
    #[serde(rename = "EXTENDED_V0513_POKEMON_PANSEAR_NORMAL")]
    ExtendedV0513PokemonPansearNormal,
    #[serde(rename = "EXTENDED_V0514_POKEMON_SIMISEAR")]
    ExtendedV0514PokemonSimisear,
    #[serde(rename = "EXTENDED_V0514_POKEMON_SIMISEAR_NORMAL")]
    ExtendedV0514PokemonSimisearNormal,
    #[serde(rename = "EXTENDED_V0515_POKEMON_PANPOUR")]
    ExtendedV0515PokemonPanpour,
    #[serde(rename = "EXTENDED_V0515_POKEMON_PANPOUR_NORMAL")]
    ExtendedV0515PokemonPanpourNormal,
    #[serde(rename = "EXTENDED_V0516_POKEMON_SIMIPOUR")]
    ExtendedV0516PokemonSimipour,
    #[serde(rename = "EXTENDED_V0516_POKEMON_SIMIPOUR_NORMAL")]
    ExtendedV0516PokemonSimipourNormal,
    #[serde(rename = "EXTENDED_V0517_POKEMON_MUNNA")]
    ExtendedV0517PokemonMunna,
    #[serde(rename = "EXTENDED_V0517_POKEMON_MUNNA_NORMAL")]
    ExtendedV0517PokemonMunnaNormal,
    #[serde(rename = "EXTENDED_V0518_POKEMON_MUSHARNA")]
    ExtendedV0518PokemonMusharna,
    #[serde(rename = "EXTENDED_V0518_POKEMON_MUSHARNA_NORMAL")]
    ExtendedV0518PokemonMusharnaNormal,
    #[serde(rename = "EXTENDED_V0519_POKEMON_PIDOVE")]
    ExtendedV0519PokemonPidove,
    #[serde(rename = "EXTENDED_V0519_POKEMON_PIDOVE_NORMAL")]
    ExtendedV0519PokemonPidoveNormal,
    #[serde(rename = "EXTENDED_V0520_POKEMON_TRANQUILL")]
    ExtendedV0520PokemonTranquill,
    #[serde(rename = "EXTENDED_V0520_POKEMON_TRANQUILL_NORMAL")]
    ExtendedV0520PokemonTranquillNormal,
    #[serde(rename = "EXTENDED_V0521_POKEMON_UNFEZANT")]
    ExtendedV0521PokemonUnfezant,
    #[serde(rename = "EXTENDED_V0521_POKEMON_UNFEZANT_NORMAL")]
    ExtendedV0521PokemonUnfezantNormal,
    #[serde(rename = "EXTENDED_V0522_POKEMON_BLITZLE")]
    ExtendedV0522PokemonBlitzle,
    #[serde(rename = "EXTENDED_V0522_POKEMON_BLITZLE_NORMAL")]
    ExtendedV0522PokemonBlitzleNormal,
    #[serde(rename = "EXTENDED_V0523_POKEMON_ZEBSTRIKA")]
    ExtendedV0523PokemonZebstrika,
    #[serde(rename = "EXTENDED_V0523_POKEMON_ZEBSTRIKA_NORMAL")]
    ExtendedV0523PokemonZebstrikaNormal,
    #[serde(rename = "EXTENDED_V0524_POKEMON_ROGGENROLA")]
    ExtendedV0524PokemonRoggenrola,
    #[serde(rename = "EXTENDED_V0524_POKEMON_ROGGENROLA_NORMAL")]
    ExtendedV0524PokemonRoggenrolaNormal,
    #[serde(rename = "EXTENDED_V0525_POKEMON_BOLDORE")]
    ExtendedV0525PokemonBoldore,
    #[serde(rename = "EXTENDED_V0525_POKEMON_BOLDORE_NORMAL")]
    ExtendedV0525PokemonBoldoreNormal,
    #[serde(rename = "EXTENDED_V0526_POKEMON_GIGALITH")]
    ExtendedV0526PokemonGigalith,
    #[serde(rename = "EXTENDED_V0526_POKEMON_GIGALITH_NORMAL")]
    ExtendedV0526PokemonGigalithNormal,
    #[serde(rename = "EXTENDED_V0527_POKEMON_WOOBAT")]
    ExtendedV0527PokemonWoobat,
    #[serde(rename = "EXTENDED_V0527_POKEMON_WOOBAT_NORMAL")]
    ExtendedV0527PokemonWoobatNormal,
    #[serde(rename = "EXTENDED_V0528_POKEMON_SWOOBAT")]
    ExtendedV0528PokemonSwoobat,
    #[serde(rename = "EXTENDED_V0528_POKEMON_SWOOBAT_NORMAL")]
    ExtendedV0528PokemonSwoobatNormal,
    #[serde(rename = "EXTENDED_V0529_POKEMON_DRILBUR")]
    ExtendedV0529PokemonDrilbur,
    #[serde(rename = "EXTENDED_V0529_POKEMON_DRILBUR_NORMAL")]
    ExtendedV0529PokemonDrilburNormal,
    #[serde(rename = "EXTENDED_V0530_POKEMON_EXCADRILL")]
    ExtendedV0530PokemonExcadrill,
    #[serde(rename = "EXTENDED_V0530_POKEMON_EXCADRILL_NORMAL")]
    ExtendedV0530PokemonExcadrillNormal,
    #[serde(rename = "EXTENDED_V0531_POKEMON_AUDINO")]
    ExtendedV0531PokemonAudino,
    #[serde(rename = "EXTENDED_V0531_POKEMON_AUDINO_NORMAL")]
    ExtendedV0531PokemonAudinoNormal,
    #[serde(rename = "EXTENDED_V0532_POKEMON_TIMBURR")]
    ExtendedV0532PokemonTimburr,
    #[serde(rename = "EXTENDED_V0532_POKEMON_TIMBURR_NORMAL")]
    ExtendedV0532PokemonTimburrNormal,
    #[serde(rename = "EXTENDED_V0533_POKEMON_GURDURR")]
    ExtendedV0533PokemonGurdurr,
    #[serde(rename = "EXTENDED_V0533_POKEMON_GURDURR_NORMAL")]
    ExtendedV0533PokemonGurdurrNormal,
    #[serde(rename = "EXTENDED_V0534_POKEMON_CONKELDURR")]
    ExtendedV0534PokemonConkeldurr,
    #[serde(rename = "EXTENDED_V0534_POKEMON_CONKELDURR_NORMAL")]
    ExtendedV0534PokemonConkeldurrNormal,
    #[serde(rename = "EXTENDED_V0535_POKEMON_TYMPOLE")]
    ExtendedV0535PokemonTympole,
    #[serde(rename = "EXTENDED_V0535_POKEMON_TYMPOLE_NORMAL")]
    ExtendedV0535PokemonTympoleNormal,
    #[serde(rename = "EXTENDED_V0536_POKEMON_PALPITOAD")]
    ExtendedV0536PokemonPalpitoad,
    #[serde(rename = "EXTENDED_V0536_POKEMON_PALPITOAD_NORMAL")]
    ExtendedV0536PokemonPalpitoadNormal,
    #[serde(rename = "EXTENDED_V0537_POKEMON_SEISMITOAD")]
    ExtendedV0537PokemonSeismitoad,
    #[serde(rename = "EXTENDED_V0537_POKEMON_SEISMITOAD_NORMAL")]
    ExtendedV0537PokemonSeismitoadNormal,
    #[serde(rename = "EXTENDED_V0538_POKEMON_THROH")]
    ExtendedV0538PokemonThroh,
    #[serde(rename = "EXTENDED_V0538_POKEMON_THROH_NORMAL")]
    ExtendedV0538PokemonThrohNormal,
    #[serde(rename = "EXTENDED_V0539_POKEMON_SAWK")]
    ExtendedV0539PokemonSawk,
    #[serde(rename = "EXTENDED_V0539_POKEMON_SAWK_NORMAL")]
    ExtendedV0539PokemonSawkNormal,
    #[serde(rename = "EXTENDED_V0540_POKEMON_SEWADDLE")]
    ExtendedV0540PokemonSewaddle,
    #[serde(rename = "EXTENDED_V0540_POKEMON_SEWADDLE_NORMAL")]
    ExtendedV0540PokemonSewaddleNormal,
    #[serde(rename = "EXTENDED_V0541_POKEMON_SWADLOON")]
    ExtendedV0541PokemonSwadloon,
    #[serde(rename = "EXTENDED_V0541_POKEMON_SWADLOON_NORMAL")]
    ExtendedV0541PokemonSwadloonNormal,
    #[serde(rename = "EXTENDED_V0542_POKEMON_LEAVANNY")]
    ExtendedV0542PokemonLeavanny,
    #[serde(rename = "EXTENDED_V0542_POKEMON_LEAVANNY_NORMAL")]
    ExtendedV0542PokemonLeavannyNormal,
    #[serde(rename = "EXTENDED_V0543_POKEMON_VENIPEDE")]
    ExtendedV0543PokemonVenipede,
    #[serde(rename = "EXTENDED_V0543_POKEMON_VENIPEDE_NORMAL")]
    ExtendedV0543PokemonVenipedeNormal,
    #[serde(rename = "EXTENDED_V0544_POKEMON_WHIRLIPEDE")]
    ExtendedV0544PokemonWhirlipede,
    #[serde(rename = "EXTENDED_V0544_POKEMON_WHIRLIPEDE_NORMAL")]
    ExtendedV0544PokemonWhirlipedeNormal,
    #[serde(rename = "EXTENDED_V0545_POKEMON_SCOLIPEDE")]
    ExtendedV0545PokemonScolipede,
    #[serde(rename = "EXTENDED_V0545_POKEMON_SCOLIPEDE_NORMAL")]
    ExtendedV0545PokemonScolipedeNormal,
    #[serde(rename = "EXTENDED_V0546_POKEMON_COTTONEE")]
    ExtendedV0546PokemonCottonee,
    #[serde(rename = "EXTENDED_V0546_POKEMON_COTTONEE_NORMAL")]
    ExtendedV0546PokemonCottoneeNormal,
    #[serde(rename = "EXTENDED_V0547_POKEMON_WHIMSICOTT")]
    ExtendedV0547PokemonWhimsicott,
    #[serde(rename = "EXTENDED_V0547_POKEMON_WHIMSICOTT_NORMAL")]
    ExtendedV0547PokemonWhimsicottNormal,
    #[serde(rename = "EXTENDED_V0548_POKEMON_PETILIL")]
    ExtendedV0548PokemonPetilil,
    #[serde(rename = "EXTENDED_V0548_POKEMON_PETILIL_NORMAL")]
    ExtendedV0548PokemonPetililNormal,
    #[serde(rename = "EXTENDED_V0549_POKEMON_LILLIGANT")]
    ExtendedV0549PokemonLilligant,
    #[serde(rename = "EXTENDED_V0549_POKEMON_LILLIGANT_HISUIAN")]
    ExtendedV0549PokemonLilligantHisuian,
    #[serde(rename = "EXTENDED_V0549_POKEMON_LILLIGANT_NORMAL")]
    ExtendedV0549PokemonLilligantNormal,
    #[serde(rename = "EXTENDED_V0550_POKEMON_BASCULIN")]
    ExtendedV0550PokemonBasculin,
    #[serde(rename = "EXTENDED_V0550_POKEMON_BASCULIN_BLUE_STRIPED")]
    ExtendedV0550PokemonBasculinBlueStriped,
    #[serde(rename = "EXTENDED_V0550_POKEMON_BASCULIN_RED_STRIPED")]
    ExtendedV0550PokemonBasculinRedStriped,
    #[serde(rename = "EXTENDED_V0550_POKEMON_BASCULIN_WHITE_STRIPED")]
    ExtendedV0550PokemonBasculinWhiteStriped,
    #[serde(rename = "EXTENDED_V0551_POKEMON_SANDILE")]
    ExtendedV0551PokemonSandile,
    #[serde(rename = "EXTENDED_V0551_POKEMON_SANDILE_NORMAL")]
    ExtendedV0551PokemonSandileNormal,
    #[serde(rename = "EXTENDED_V0552_POKEMON_KROKOROK")]
    ExtendedV0552PokemonKrokorok,
    #[serde(rename = "EXTENDED_V0552_POKEMON_KROKOROK_NORMAL")]
    ExtendedV0552PokemonKrokorokNormal,
    #[serde(rename = "EXTENDED_V0553_POKEMON_KROOKODILE")]
    ExtendedV0553PokemonKrookodile,
    #[serde(rename = "EXTENDED_V0553_POKEMON_KROOKODILE_NORMAL")]
    ExtendedV0553PokemonKrookodileNormal,
    #[serde(rename = "EXTENDED_V0554_POKEMON_DARUMAKA")]
    ExtendedV0554PokemonDarumaka,
    #[serde(rename = "EXTENDED_V0554_POKEMON_DARUMAKA_GALARIAN")]
    ExtendedV0554PokemonDarumakaGalarian,
    #[serde(rename = "EXTENDED_V0554_POKEMON_DARUMAKA_NORMAL")]
    ExtendedV0554PokemonDarumakaNormal,
    #[serde(rename = "EXTENDED_V0555_POKEMON_DARMANITAN")]
    ExtendedV0555PokemonDarmanitan,
    #[serde(rename = "EXTENDED_V0555_POKEMON_DARMANITAN_GALARIAN_STANDARD")]
    ExtendedV0555PokemonDarmanitanGalarianStandard,
    #[serde(rename = "EXTENDED_V0555_POKEMON_DARMANITAN_GALARIAN_ZEN")]
    ExtendedV0555PokemonDarmanitanGalarianZen,
    #[serde(rename = "EXTENDED_V0555_POKEMON_DARMANITAN_STANDARD")]
    ExtendedV0555PokemonDarmanitanStandard,
    #[serde(rename = "EXTENDED_V0555_POKEMON_DARMANITAN_ZEN")]
    ExtendedV0555PokemonDarmanitanZen,
    #[serde(rename = "EXTENDED_V0556_POKEMON_MARACTUS")]
    ExtendedV0556PokemonMaractus,
    #[serde(rename = "EXTENDED_V0556_POKEMON_MARACTUS_NORMAL")]
    ExtendedV0556PokemonMaractusNormal,
    #[serde(rename = "EXTENDED_V0557_POKEMON_DWEBBLE")]
    ExtendedV0557PokemonDwebble,
    #[serde(rename = "EXTENDED_V0557_POKEMON_DWEBBLE_NORMAL")]
    ExtendedV0557PokemonDwebbleNormal,
    #[serde(rename = "EXTENDED_V0558_POKEMON_CRUSTLE")]
    ExtendedV0558PokemonCrustle,
    #[serde(rename = "EXTENDED_V0558_POKEMON_CRUSTLE_NORMAL")]
    ExtendedV0558PokemonCrustleNormal,
    #[serde(rename = "EXTENDED_V0559_POKEMON_SCRAGGY")]
    ExtendedV0559PokemonScraggy,
    #[serde(rename = "EXTENDED_V0559_POKEMON_SCRAGGY_NORMAL")]
    ExtendedV0559PokemonScraggyNormal,
    #[serde(rename = "EXTENDED_V0560_POKEMON_SCRAFTY")]
    ExtendedV0560PokemonScrafty,
    #[serde(rename = "EXTENDED_V0560_POKEMON_SCRAFTY_NORMAL")]
    ExtendedV0560PokemonScraftyNormal,
    #[serde(rename = "EXTENDED_V0561_POKEMON_SIGILYPH")]
    ExtendedV0561PokemonSigilyph,
    #[serde(rename = "EXTENDED_V0561_POKEMON_SIGILYPH_NORMAL")]
    ExtendedV0561PokemonSigilyphNormal,
    #[serde(rename = "EXTENDED_V0562_POKEMON_YAMASK")]
    ExtendedV0562PokemonYamask,
    #[serde(rename = "EXTENDED_V0562_POKEMON_YAMASK_GALARIAN")]
    ExtendedV0562PokemonYamaskGalarian,
    #[serde(rename = "EXTENDED_V0562_POKEMON_YAMASK_NORMAL")]
    ExtendedV0562PokemonYamaskNormal,
    #[serde(rename = "EXTENDED_V0563_POKEMON_COFAGRIGUS")]
    ExtendedV0563PokemonCofagrigus,
    #[serde(rename = "EXTENDED_V0563_POKEMON_COFAGRIGUS_NORMAL")]
    ExtendedV0563PokemonCofagrigusNormal,
    #[serde(rename = "EXTENDED_V0564_POKEMON_TIRTOUGA")]
    ExtendedV0564PokemonTirtouga,
    #[serde(rename = "EXTENDED_V0564_POKEMON_TIRTOUGA_NORMAL")]
    ExtendedV0564PokemonTirtougaNormal,
    #[serde(rename = "EXTENDED_V0565_POKEMON_CARRACOSTA")]
    ExtendedV0565PokemonCarracosta,
    #[serde(rename = "EXTENDED_V0565_POKEMON_CARRACOSTA_NORMAL")]
    ExtendedV0565PokemonCarracostaNormal,
    #[serde(rename = "EXTENDED_V0566_POKEMON_ARCHEN")]
    ExtendedV0566PokemonArchen,
    #[serde(rename = "EXTENDED_V0566_POKEMON_ARCHEN_NORMAL")]
    ExtendedV0566PokemonArchenNormal,
    #[serde(rename = "EXTENDED_V0567_POKEMON_ARCHEOPS")]
    ExtendedV0567PokemonArcheops,
    #[serde(rename = "EXTENDED_V0567_POKEMON_ARCHEOPS_NORMAL")]
    ExtendedV0567PokemonArcheopsNormal,
    #[serde(rename = "EXTENDED_V0568_POKEMON_TRUBBISH")]
    ExtendedV0568PokemonTrubbish,
    #[serde(rename = "EXTENDED_V0568_POKEMON_TRUBBISH_NORMAL")]
    ExtendedV0568PokemonTrubbishNormal,
    #[serde(rename = "EXTENDED_V0569_POKEMON_GARBODOR")]
    ExtendedV0569PokemonGarbodor,
    #[serde(rename = "EXTENDED_V0569_POKEMON_GARBODOR_NORMAL")]
    ExtendedV0569PokemonGarbodorNormal,
    #[serde(rename = "EXTENDED_V0570_POKEMON_ZORUA")]
    ExtendedV0570PokemonZorua,
    #[serde(rename = "EXTENDED_V0570_POKEMON_ZORUA_HISUIAN")]
    ExtendedV0570PokemonZoruaHisuian,
    #[serde(rename = "EXTENDED_V0570_POKEMON_ZORUA_NORMAL")]
    ExtendedV0570PokemonZoruaNormal,
    #[serde(rename = "EXTENDED_V0571_POKEMON_ZOROARK")]
    ExtendedV0571PokemonZoroark,
    #[serde(rename = "EXTENDED_V0571_POKEMON_ZOROARK_HISUIAN")]
    ExtendedV0571PokemonZoroarkHisuian,
    #[serde(rename = "EXTENDED_V0571_POKEMON_ZOROARK_NORMAL")]
    ExtendedV0571PokemonZoroarkNormal,
    #[serde(rename = "EXTENDED_V0572_POKEMON_MINCCINO")]
    ExtendedV0572PokemonMinccino,
    #[serde(rename = "EXTENDED_V0572_POKEMON_MINCCINO_NORMAL")]
    ExtendedV0572PokemonMinccinoNormal,
    #[serde(rename = "EXTENDED_V0573_POKEMON_CINCCINO")]
    ExtendedV0573PokemonCinccino,
    #[serde(rename = "EXTENDED_V0573_POKEMON_CINCCINO_NORMAL")]
    ExtendedV0573PokemonCinccinoNormal,
    #[serde(rename = "EXTENDED_V0574_POKEMON_GOTHITA")]
    ExtendedV0574PokemonGothita,
    #[serde(rename = "EXTENDED_V0574_POKEMON_GOTHITA_NORMAL")]
    ExtendedV0574PokemonGothitaNormal,
    #[serde(rename = "EXTENDED_V0575_POKEMON_GOTHORITA")]
    ExtendedV0575PokemonGothorita,
    #[serde(rename = "EXTENDED_V0575_POKEMON_GOTHORITA_NORMAL")]
    ExtendedV0575PokemonGothoritaNormal,
    #[serde(rename = "EXTENDED_V0576_POKEMON_GOTHITELLE")]
    ExtendedV0576PokemonGothitelle,
    #[serde(rename = "EXTENDED_V0576_POKEMON_GOTHITELLE_NORMAL")]
    ExtendedV0576PokemonGothitelleNormal,
    #[serde(rename = "EXTENDED_V0577_POKEMON_SOLOSIS")]
    ExtendedV0577PokemonSolosis,
    #[serde(rename = "EXTENDED_V0577_POKEMON_SOLOSIS_NORMAL")]
    ExtendedV0577PokemonSolosisNormal,
    #[serde(rename = "EXTENDED_V0578_POKEMON_DUOSION")]
    ExtendedV0578PokemonDuosion,
    #[serde(rename = "EXTENDED_V0578_POKEMON_DUOSION_NORMAL")]
    ExtendedV0578PokemonDuosionNormal,
    #[serde(rename = "EXTENDED_V0579_POKEMON_REUNICLUS")]
    ExtendedV0579PokemonReuniclus,
    #[serde(rename = "EXTENDED_V0579_POKEMON_REUNICLUS_NORMAL")]
    ExtendedV0579PokemonReuniclusNormal,
    #[serde(rename = "EXTENDED_V0580_POKEMON_DUCKLETT")]
    ExtendedV0580PokemonDucklett,
    #[serde(rename = "EXTENDED_V0580_POKEMON_DUCKLETT_NORMAL")]
    ExtendedV0580PokemonDucklettNormal,
    #[serde(rename = "EXTENDED_V0581_POKEMON_SWANNA")]
    ExtendedV0581PokemonSwanna,
    #[serde(rename = "EXTENDED_V0581_POKEMON_SWANNA_NORMAL")]
    ExtendedV0581PokemonSwannaNormal,
    #[serde(rename = "EXTENDED_V0582_POKEMON_VANILLITE")]
    ExtendedV0582PokemonVanillite,
    #[serde(rename = "EXTENDED_V0582_POKEMON_VANILLITE_NORMAL")]
    ExtendedV0582PokemonVanilliteNormal,
    #[serde(rename = "EXTENDED_V0583_POKEMON_VANILLISH")]
    ExtendedV0583PokemonVanillish,
    #[serde(rename = "EXTENDED_V0583_POKEMON_VANILLISH_NORMAL")]
    ExtendedV0583PokemonVanillishNormal,
    #[serde(rename = "EXTENDED_V0584_POKEMON_VANILLUXE")]
    ExtendedV0584PokemonVanilluxe,
    #[serde(rename = "EXTENDED_V0584_POKEMON_VANILLUXE_NORMAL")]
    ExtendedV0584PokemonVanilluxeNormal,
    #[serde(rename = "EXTENDED_V0585_POKEMON_DEERLING")]
    ExtendedV0585PokemonDeerling,
    #[serde(rename = "EXTENDED_V0585_POKEMON_DEERLING_AUTUMN")]
    ExtendedV0585PokemonDeerlingAutumn,
    #[serde(rename = "EXTENDED_V0585_POKEMON_DEERLING_SPRING")]
    ExtendedV0585PokemonDeerlingSpring,
    #[serde(rename = "EXTENDED_V0585_POKEMON_DEERLING_SUMMER")]
    ExtendedV0585PokemonDeerlingSummer,
    #[serde(rename = "EXTENDED_V0585_POKEMON_DEERLING_WINTER")]
    ExtendedV0585PokemonDeerlingWinter,
    #[serde(rename = "EXTENDED_V0586_POKEMON_SAWSBUCK")]
    ExtendedV0586PokemonSawsbuck,
    #[serde(rename = "EXTENDED_V0586_POKEMON_SAWSBUCK_AUTUMN")]
    ExtendedV0586PokemonSawsbuckAutumn,
    #[serde(rename = "EXTENDED_V0586_POKEMON_SAWSBUCK_SPRING")]
    ExtendedV0586PokemonSawsbuckSpring,
    #[serde(rename = "EXTENDED_V0586_POKEMON_SAWSBUCK_SUMMER")]
    ExtendedV0586PokemonSawsbuckSummer,
    #[serde(rename = "EXTENDED_V0586_POKEMON_SAWSBUCK_WINTER")]
    ExtendedV0586PokemonSawsbuckWinter,
    #[serde(rename = "EXTENDED_V0587_POKEMON_EMOLGA")]
    ExtendedV0587PokemonEmolga,
    #[serde(rename = "EXTENDED_V0587_POKEMON_EMOLGA_NORMAL")]
    ExtendedV0587PokemonEmolgaNormal,
    #[serde(rename = "EXTENDED_V0588_POKEMON_KARRABLAST")]
    ExtendedV0588PokemonKarrablast,
    #[serde(rename = "EXTENDED_V0588_POKEMON_KARRABLAST_NORMAL")]
    ExtendedV0588PokemonKarrablastNormal,
    #[serde(rename = "EXTENDED_V0589_POKEMON_ESCAVALIER")]
    ExtendedV0589PokemonEscavalier,
    #[serde(rename = "EXTENDED_V0589_POKEMON_ESCAVALIER_NORMAL")]
    ExtendedV0589PokemonEscavalierNormal,
    #[serde(rename = "EXTENDED_V0590_POKEMON_FOONGUS")]
    ExtendedV0590PokemonFoongus,
    #[serde(rename = "EXTENDED_V0590_POKEMON_FOONGUS_NORMAL")]
    ExtendedV0590PokemonFoongusNormal,
    #[serde(rename = "EXTENDED_V0591_POKEMON_AMOONGUSS")]
    ExtendedV0591PokemonAmoonguss,
    #[serde(rename = "EXTENDED_V0591_POKEMON_AMOONGUSS_NORMAL")]
    ExtendedV0591PokemonAmoongussNormal,
    #[serde(rename = "EXTENDED_V0592_POKEMON_FRILLISH")]
    ExtendedV0592PokemonFrillish,
    #[serde(rename = "EXTENDED_V0592_POKEMON_FRILLISH_FEMALE")]
    ExtendedV0592PokemonFrillishFemale,
    #[serde(rename = "EXTENDED_V0592_POKEMON_FRILLISH_NORMAL")]
    ExtendedV0592PokemonFrillishNormal,
    #[serde(rename = "EXTENDED_V0593_POKEMON_JELLICENT")]
    ExtendedV0593PokemonJellicent,
    #[serde(rename = "EXTENDED_V0593_POKEMON_JELLICENT_FEMALE")]
    ExtendedV0593PokemonJellicentFemale,
    #[serde(rename = "EXTENDED_V0593_POKEMON_JELLICENT_NORMAL")]
    ExtendedV0593PokemonJellicentNormal,
    #[serde(rename = "EXTENDED_V0594_POKEMON_ALOMOMOLA")]
    ExtendedV0594PokemonAlomomola,
    #[serde(rename = "EXTENDED_V0594_POKEMON_ALOMOMOLA_NORMAL")]
    ExtendedV0594PokemonAlomomolaNormal,
    #[serde(rename = "EXTENDED_V0595_POKEMON_JOLTIK")]
    ExtendedV0595PokemonJoltik,
    #[serde(rename = "EXTENDED_V0595_POKEMON_JOLTIK_NORMAL")]
    ExtendedV0595PokemonJoltikNormal,
    #[serde(rename = "EXTENDED_V0596_POKEMON_GALVANTULA")]
    ExtendedV0596PokemonGalvantula,
    #[serde(rename = "EXTENDED_V0596_POKEMON_GALVANTULA_NORMAL")]
    ExtendedV0596PokemonGalvantulaNormal,
    #[serde(rename = "EXTENDED_V0597_POKEMON_FERROSEED")]
    ExtendedV0597PokemonFerroseed,
    #[serde(rename = "EXTENDED_V0597_POKEMON_FERROSEED_NORMAL")]
    ExtendedV0597PokemonFerroseedNormal,
    #[serde(rename = "EXTENDED_V0598_POKEMON_FERROTHORN")]
    ExtendedV0598PokemonFerrothorn,
    #[serde(rename = "EXTENDED_V0598_POKEMON_FERROTHORN_NORMAL")]
    ExtendedV0598PokemonFerrothornNormal,
    #[serde(rename = "EXTENDED_V0599_POKEMON_KLINK")]
    ExtendedV0599PokemonKlink,
    #[serde(rename = "EXTENDED_V0599_POKEMON_KLINK_NORMAL")]
    ExtendedV0599PokemonKlinkNormal,
    #[serde(rename = "EXTENDED_V0600_POKEMON_KLANG")]
    ExtendedV0600PokemonKlang,
    #[serde(rename = "EXTENDED_V0600_POKEMON_KLANG_NORMAL")]
    ExtendedV0600PokemonKlangNormal,
    #[serde(rename = "EXTENDED_V0601_POKEMON_KLINKLANG")]
    ExtendedV0601PokemonKlinklang,
    #[serde(rename = "EXTENDED_V0601_POKEMON_KLINKLANG_NORMAL")]
    ExtendedV0601PokemonKlinklangNormal,
    #[serde(rename = "EXTENDED_V0602_POKEMON_TYNAMO")]
    ExtendedV0602PokemonTynamo,
    #[serde(rename = "EXTENDED_V0602_POKEMON_TYNAMO_NORMAL")]
    ExtendedV0602PokemonTynamoNormal,
    #[serde(rename = "EXTENDED_V0603_POKEMON_EELEKTRIK")]
    ExtendedV0603PokemonEelektrik,
    #[serde(rename = "EXTENDED_V0603_POKEMON_EELEKTRIK_NORMAL")]
    ExtendedV0603PokemonEelektrikNormal,
    #[serde(rename = "EXTENDED_V0604_POKEMON_EELEKTROSS")]
    ExtendedV0604PokemonEelektross,
    #[serde(rename = "EXTENDED_V0604_POKEMON_EELEKTROSS_NORMAL")]
    ExtendedV0604PokemonEelektrossNormal,
    #[serde(rename = "EXTENDED_V0605_POKEMON_ELGYEM")]
    ExtendedV0605PokemonElgyem,
    #[serde(rename = "EXTENDED_V0605_POKEMON_ELGYEM_NORMAL")]
    ExtendedV0605PokemonElgyemNormal,
    #[serde(rename = "EXTENDED_V0606_POKEMON_BEHEEYEM")]
    ExtendedV0606PokemonBeheeyem,
    #[serde(rename = "EXTENDED_V0606_POKEMON_BEHEEYEM_NORMAL")]
    ExtendedV0606PokemonBeheeyemNormal,
    #[serde(rename = "EXTENDED_V0607_POKEMON_LITWICK")]
    ExtendedV0607PokemonLitwick,
    #[serde(rename = "EXTENDED_V0607_POKEMON_LITWICK_NORMAL")]
    ExtendedV0607PokemonLitwickNormal,
    #[serde(rename = "EXTENDED_V0608_POKEMON_LAMPENT")]
    ExtendedV0608PokemonLampent,
    #[serde(rename = "EXTENDED_V0608_POKEMON_LAMPENT_NORMAL")]
    ExtendedV0608PokemonLampentNormal,
    #[serde(rename = "EXTENDED_V0609_POKEMON_CHANDELURE")]
    ExtendedV0609PokemonChandelure,
    #[serde(rename = "EXTENDED_V0609_POKEMON_CHANDELURE_NORMAL")]
    ExtendedV0609PokemonChandelureNormal,
    #[serde(rename = "EXTENDED_V0610_POKEMON_AXEW")]
    ExtendedV0610PokemonAxew,
    #[serde(rename = "EXTENDED_V0610_POKEMON_AXEW_NORMAL")]
    ExtendedV0610PokemonAxewNormal,
    #[serde(rename = "EXTENDED_V0611_POKEMON_FRAXURE")]
    ExtendedV0611PokemonFraxure,
    #[serde(rename = "EXTENDED_V0611_POKEMON_FRAXURE_NORMAL")]
    ExtendedV0611PokemonFraxureNormal,
    #[serde(rename = "EXTENDED_V0612_POKEMON_HAXORUS")]
    ExtendedV0612PokemonHaxorus,
    #[serde(rename = "EXTENDED_V0612_POKEMON_HAXORUS_NORMAL")]
    ExtendedV0612PokemonHaxorusNormal,
    #[serde(rename = "EXTENDED_V0613_POKEMON_CUBCHOO")]
    ExtendedV0613PokemonCubchoo,
    #[serde(rename = "EXTENDED_V0613_POKEMON_CUBCHOO_NORMAL")]
    ExtendedV0613PokemonCubchooNormal,
    #[serde(rename = "EXTENDED_V0613_POKEMON_CUBCHOO_WINTER_2020")]
    ExtendedV0613PokemonCubchooWinter2020,
    #[serde(rename = "EXTENDED_V0614_POKEMON_BEARTIC")]
    ExtendedV0614PokemonBeartic,
    #[serde(rename = "EXTENDED_V0614_POKEMON_BEARTIC_NORMAL")]
    ExtendedV0614PokemonBearticNormal,
    #[serde(rename = "EXTENDED_V0614_POKEMON_BEARTIC_WINTER_2020")]
    ExtendedV0614PokemonBearticWinter2020,
    #[serde(rename = "EXTENDED_V0615_POKEMON_CRYOGONAL")]
    ExtendedV0615PokemonCryogonal,
    #[serde(rename = "EXTENDED_V0615_POKEMON_CRYOGONAL_NORMAL")]
    ExtendedV0615PokemonCryogonalNormal,
    #[serde(rename = "EXTENDED_V0616_POKEMON_SHELMET")]
    ExtendedV0616PokemonShelmet,
    #[serde(rename = "EXTENDED_V0616_POKEMON_SHELMET_NORMAL")]
    ExtendedV0616PokemonShelmetNormal,
    #[serde(rename = "EXTENDED_V0617_POKEMON_ACCELGOR")]
    ExtendedV0617PokemonAccelgor,
    #[serde(rename = "EXTENDED_V0617_POKEMON_ACCELGOR_NORMAL")]
    ExtendedV0617PokemonAccelgorNormal,
    #[serde(rename = "EXTENDED_V0618_POKEMON_STUNFISK")]
    ExtendedV0618PokemonStunfisk,
    #[serde(rename = "EXTENDED_V0618_POKEMON_STUNFISK_GALARIAN")]
    ExtendedV0618PokemonStunfiskGalarian,
    #[serde(rename = "EXTENDED_V0618_POKEMON_STUNFISK_NORMAL")]
    ExtendedV0618PokemonStunfiskNormal,
    #[serde(rename = "EXTENDED_V0619_POKEMON_MIENFOO")]
    ExtendedV0619PokemonMienfoo,
    #[serde(rename = "EXTENDED_V0619_POKEMON_MIENFOO_NORMAL")]
    ExtendedV0619PokemonMienfooNormal,
    #[serde(rename = "EXTENDED_V0620_POKEMON_MIENSHAO")]
    ExtendedV0620PokemonMienshao,
    #[serde(rename = "EXTENDED_V0620_POKEMON_MIENSHAO_NORMAL")]
    ExtendedV0620PokemonMienshaoNormal,
    #[serde(rename = "EXTENDED_V0621_POKEMON_DRUDDIGON")]
    ExtendedV0621PokemonDruddigon,
    #[serde(rename = "EXTENDED_V0621_POKEMON_DRUDDIGON_NORMAL")]
    ExtendedV0621PokemonDruddigonNormal,
    #[serde(rename = "EXTENDED_V0622_POKEMON_GOLETT")]
    ExtendedV0622PokemonGolett,
    #[serde(rename = "EXTENDED_V0622_POKEMON_GOLETT_NORMAL")]
    ExtendedV0622PokemonGolettNormal,
    #[serde(rename = "EXTENDED_V0623_POKEMON_GOLURK")]
    ExtendedV0623PokemonGolurk,
    #[serde(rename = "EXTENDED_V0623_POKEMON_GOLURK_NORMAL")]
    ExtendedV0623PokemonGolurkNormal,
    #[serde(rename = "EXTENDED_V0624_POKEMON_PAWNIARD")]
    ExtendedV0624PokemonPawniard,
    #[serde(rename = "EXTENDED_V0624_POKEMON_PAWNIARD_NORMAL")]
    ExtendedV0624PokemonPawniardNormal,
    #[serde(rename = "EXTENDED_V0625_POKEMON_BISHARP")]
    ExtendedV0625PokemonBisharp,
    #[serde(rename = "EXTENDED_V0625_POKEMON_BISHARP_NORMAL")]
    ExtendedV0625PokemonBisharpNormal,
    #[serde(rename = "EXTENDED_V0626_POKEMON_BOUFFALANT")]
    ExtendedV0626PokemonBouffalant,
    #[serde(rename = "EXTENDED_V0626_POKEMON_BOUFFALANT_NORMAL")]
    ExtendedV0626PokemonBouffalantNormal,
    #[serde(rename = "EXTENDED_V0627_POKEMON_RUFFLET")]
    ExtendedV0627PokemonRufflet,
    #[serde(rename = "EXTENDED_V0627_POKEMON_RUFFLET_NORMAL")]
    ExtendedV0627PokemonRuffletNormal,
    #[serde(rename = "EXTENDED_V0628_POKEMON_BRAVIARY")]
    ExtendedV0628PokemonBraviary,
    #[serde(rename = "EXTENDED_V0628_POKEMON_BRAVIARY_HISUIAN")]
    ExtendedV0628PokemonBraviaryHisuian,
    #[serde(rename = "EXTENDED_V0628_POKEMON_BRAVIARY_NORMAL")]
    ExtendedV0628PokemonBraviaryNormal,
    #[serde(rename = "EXTENDED_V0629_POKEMON_VULLABY")]
    ExtendedV0629PokemonVullaby,
    #[serde(rename = "EXTENDED_V0629_POKEMON_VULLABY_NORMAL")]
    ExtendedV0629PokemonVullabyNormal,
    #[serde(rename = "EXTENDED_V0630_POKEMON_MANDIBUZZ")]
    ExtendedV0630PokemonMandibuzz,
    #[serde(rename = "EXTENDED_V0630_POKEMON_MANDIBUZZ_NORMAL")]
    ExtendedV0630PokemonMandibuzzNormal,
    #[serde(rename = "EXTENDED_V0631_POKEMON_HEATMOR")]
    ExtendedV0631PokemonHeatmor,
    #[serde(rename = "EXTENDED_V0631_POKEMON_HEATMOR_NORMAL")]
    ExtendedV0631PokemonHeatmorNormal,
    #[serde(rename = "EXTENDED_V0632_POKEMON_DURANT")]
    ExtendedV0632PokemonDurant,
    #[serde(rename = "EXTENDED_V0632_POKEMON_DURANT_NORMAL")]
    ExtendedV0632PokemonDurantNormal,
    #[serde(rename = "EXTENDED_V0633_POKEMON_DEINO")]
    ExtendedV0633PokemonDeino,
    #[serde(rename = "EXTENDED_V0633_POKEMON_DEINO_NORMAL")]
    ExtendedV0633PokemonDeinoNormal,
    #[serde(rename = "EXTENDED_V0634_POKEMON_ZWEILOUS")]
    ExtendedV0634PokemonZweilous,
    #[serde(rename = "EXTENDED_V0634_POKEMON_ZWEILOUS_NORMAL")]
    ExtendedV0634PokemonZweilousNormal,
    #[serde(rename = "EXTENDED_V0635_POKEMON_HYDREIGON")]
    ExtendedV0635PokemonHydreigon,
    #[serde(rename = "EXTENDED_V0635_POKEMON_HYDREIGON_NORMAL")]
    ExtendedV0635PokemonHydreigonNormal,
    #[serde(rename = "EXTENDED_V0636_POKEMON_LARVESTA")]
    ExtendedV0636PokemonLarvesta,
    #[serde(rename = "EXTENDED_V0636_POKEMON_LARVESTA_NORMAL")]
    ExtendedV0636PokemonLarvestaNormal,
    #[serde(rename = "EXTENDED_V0637_POKEMON_VOLCARONA")]
    ExtendedV0637PokemonVolcarona,
    #[serde(rename = "EXTENDED_V0637_POKEMON_VOLCARONA_NORMAL")]
    ExtendedV0637PokemonVolcaronaNormal,
    #[serde(rename = "EXTENDED_V0638_POKEMON_COBALION")]
    ExtendedV0638PokemonCobalion,
    #[serde(rename = "EXTENDED_V0638_POKEMON_COBALION_NORMAL")]
    ExtendedV0638PokemonCobalionNormal,
    #[serde(rename = "EXTENDED_V0639_POKEMON_TERRAKION")]
    ExtendedV0639PokemonTerrakion,
    #[serde(rename = "EXTENDED_V0639_POKEMON_TERRAKION_NORMAL")]
    ExtendedV0639PokemonTerrakionNormal,
    #[serde(rename = "EXTENDED_V0640_POKEMON_VIRIZION")]
    ExtendedV0640PokemonVirizion,
    #[serde(rename = "EXTENDED_V0640_POKEMON_VIRIZION_NORMAL")]
    ExtendedV0640PokemonVirizionNormal,
    #[serde(rename = "EXTENDED_V0641_POKEMON_TORNADUS")]
    ExtendedV0641PokemonTornadus,
    #[serde(rename = "EXTENDED_V0641_POKEMON_TORNADUS_INCARNATE")]
    ExtendedV0641PokemonTornadusIncarnate,
    #[serde(rename = "EXTENDED_V0641_POKEMON_TORNADUS_THERIAN")]
    ExtendedV0641PokemonTornadusTherian,
    #[serde(rename = "EXTENDED_V0642_POKEMON_THUNDURUS")]
    ExtendedV0642PokemonThundurus,
    #[serde(rename = "EXTENDED_V0642_POKEMON_THUNDURUS_INCARNATE")]
    ExtendedV0642PokemonThundurusIncarnate,
    #[serde(rename = "EXTENDED_V0642_POKEMON_THUNDURUS_THERIAN")]
    ExtendedV0642PokemonThundurusTherian,
    #[serde(rename = "EXTENDED_V0643_POKEMON_RESHIRAM")]
    ExtendedV0643PokemonReshiram,
    #[serde(rename = "EXTENDED_V0643_POKEMON_RESHIRAM_NORMAL")]
    ExtendedV0643PokemonReshiramNormal,
    #[serde(rename = "EXTENDED_V0644_POKEMON_ZEKROM")]
    ExtendedV0644PokemonZekrom,
    #[serde(rename = "EXTENDED_V0644_POKEMON_ZEKROM_NORMAL")]
    ExtendedV0644PokemonZekromNormal,
    #[serde(rename = "EXTENDED_V0645_POKEMON_LANDORUS")]
    ExtendedV0645PokemonLandorus,
    #[serde(rename = "EXTENDED_V0645_POKEMON_LANDORUS_INCARNATE")]
    ExtendedV0645PokemonLandorusIncarnate,
    #[serde(rename = "EXTENDED_V0645_POKEMON_LANDORUS_THERIAN")]
    ExtendedV0645PokemonLandorusTherian,
    #[serde(rename = "EXTENDED_V0646_POKEMON_KYUREM")]
    ExtendedV0646PokemonKyurem,
    #[serde(rename = "EXTENDED_V0646_POKEMON_KYUREM_BLACK")]
    ExtendedV0646PokemonKyuremBlack,
    #[serde(rename = "EXTENDED_V0646_POKEMON_KYUREM_NORMAL")]
    ExtendedV0646PokemonKyuremNormal,
    #[serde(rename = "EXTENDED_V0646_POKEMON_KYUREM_WHITE")]
    ExtendedV0646PokemonKyuremWhite,
    #[serde(rename = "EXTENDED_V0647_POKEMON_KELDEO")]
    ExtendedV0647PokemonKeldeo,
    #[serde(rename = "EXTENDED_V0647_POKEMON_KELDEO_ORDINARY")]
    ExtendedV0647PokemonKeldeoOrdinary,
    #[serde(rename = "EXTENDED_V0647_POKEMON_KELDEO_RESOLUTE")]
    ExtendedV0647PokemonKeldeoResolute,
    #[serde(rename = "EXTENDED_V0648_POKEMON_MELOETTA")]
    ExtendedV0648PokemonMeloetta,
    #[serde(rename = "EXTENDED_V0648_POKEMON_MELOETTA_ARIA")]
    ExtendedV0648PokemonMeloettaAria,
    #[serde(rename = "EXTENDED_V0648_POKEMON_MELOETTA_PIROUETTE")]
    ExtendedV0648PokemonMeloettaPirouette,
    #[serde(rename = "EXTENDED_V0649_POKEMON_GENESECT")]
    ExtendedV0649PokemonGenesect,
    #[serde(rename = "EXTENDED_V0649_POKEMON_GENESECT_BURN")]
    ExtendedV0649PokemonGenesectBurn,
    #[serde(rename = "EXTENDED_V0649_POKEMON_GENESECT_CHILL")]
    ExtendedV0649PokemonGenesectChill,
    #[serde(rename = "EXTENDED_V0649_POKEMON_GENESECT_DOUSE")]
    ExtendedV0649PokemonGenesectDouse,
    #[serde(rename = "EXTENDED_V0649_POKEMON_GENESECT_NORMAL")]
    ExtendedV0649PokemonGenesectNormal,
    #[serde(rename = "EXTENDED_V0649_POKEMON_GENESECT_SHOCK")]
    ExtendedV0649PokemonGenesectShock,
    #[serde(rename = "EXTENDED_V0650_POKEMON_CHESPIN")]
    ExtendedV0650PokemonChespin,
    #[serde(rename = "EXTENDED_V0650_POKEMON_CHESPIN_NORMAL")]
    ExtendedV0650PokemonChespinNormal,
    #[serde(rename = "EXTENDED_V0651_POKEMON_QUILLADIN")]
    ExtendedV0651PokemonQuilladin,
    #[serde(rename = "EXTENDED_V0651_POKEMON_QUILLADIN_NORMAL")]
    ExtendedV0651PokemonQuilladinNormal,
    #[serde(rename = "EXTENDED_V0652_POKEMON_CHESNAUGHT")]
    ExtendedV0652PokemonChesnaught,
    #[serde(rename = "EXTENDED_V0652_POKEMON_CHESNAUGHT_NORMAL")]
    ExtendedV0652PokemonChesnaughtNormal,
    #[serde(rename = "EXTENDED_V0653_POKEMON_FENNEKIN")]
    ExtendedV0653PokemonFennekin,
    #[serde(rename = "EXTENDED_V0653_POKEMON_FENNEKIN_NORMAL")]
    ExtendedV0653PokemonFennekinNormal,
    #[serde(rename = "EXTENDED_V0654_POKEMON_BRAIXEN")]
    ExtendedV0654PokemonBraixen,
    #[serde(rename = "EXTENDED_V0654_POKEMON_BRAIXEN_NORMAL")]
    ExtendedV0654PokemonBraixenNormal,
    #[serde(rename = "EXTENDED_V0655_POKEMON_DELPHOX")]
    ExtendedV0655PokemonDelphox,
    #[serde(rename = "EXTENDED_V0655_POKEMON_DELPHOX_NORMAL")]
    ExtendedV0655PokemonDelphoxNormal,
    #[serde(rename = "EXTENDED_V0656_POKEMON_FROAKIE")]
    ExtendedV0656PokemonFroakie,
    #[serde(rename = "EXTENDED_V0656_POKEMON_FROAKIE_NORMAL")]
    ExtendedV0656PokemonFroakieNormal,
    #[serde(rename = "EXTENDED_V0657_POKEMON_FROGADIER")]
    ExtendedV0657PokemonFrogadier,
    #[serde(rename = "EXTENDED_V0657_POKEMON_FROGADIER_NORMAL")]
    ExtendedV0657PokemonFrogadierNormal,
    #[serde(rename = "EXTENDED_V0658_POKEMON_GRENINJA")]
    ExtendedV0658PokemonGreninja,
    #[serde(rename = "EXTENDED_V0658_POKEMON_GRENINJA_NORMAL")]
    ExtendedV0658PokemonGreninjaNormal,
    #[serde(rename = "EXTENDED_V0659_POKEMON_BUNNELBY")]
    ExtendedV0659PokemonBunnelby,
    #[serde(rename = "EXTENDED_V0659_POKEMON_BUNNELBY_NORMAL")]
    ExtendedV0659PokemonBunnelbyNormal,
    #[serde(rename = "EXTENDED_V0660_POKEMON_DIGGERSBY")]
    ExtendedV0660PokemonDiggersby,
    #[serde(rename = "EXTENDED_V0660_POKEMON_DIGGERSBY_NORMAL")]
    ExtendedV0660PokemonDiggersbyNormal,
    #[serde(rename = "EXTENDED_V0661_POKEMON_FLETCHLING")]
    ExtendedV0661PokemonFletchling,
    #[serde(rename = "EXTENDED_V0661_POKEMON_FLETCHLING_NORMAL")]
    ExtendedV0661PokemonFletchlingNormal,
    #[serde(rename = "EXTENDED_V0662_POKEMON_FLETCHINDER")]
    ExtendedV0662PokemonFletchinder,
    #[serde(rename = "EXTENDED_V0662_POKEMON_FLETCHINDER_NORMAL")]
    ExtendedV0662PokemonFletchinderNormal,
    #[serde(rename = "EXTENDED_V0663_POKEMON_TALONFLAME")]
    ExtendedV0663PokemonTalonflame,
    #[serde(rename = "EXTENDED_V0663_POKEMON_TALONFLAME_NORMAL")]
    ExtendedV0663PokemonTalonflameNormal,
    #[serde(rename = "EXTENDED_V0664_POKEMON_SCATTERBUG")]
    ExtendedV0664PokemonScatterbug,
    #[serde(rename = "EXTENDED_V0664_POKEMON_SCATTERBUG_ARCHIPELAGO")]
    ExtendedV0664PokemonScatterbugArchipelago,
    #[serde(rename = "EXTENDED_V0664_POKEMON_SCATTERBUG_CONTINENTAL")]
    ExtendedV0664PokemonScatterbugContinental,
    #[serde(rename = "EXTENDED_V0664_POKEMON_SCATTERBUG_ELEGANT")]
    ExtendedV0664PokemonScatterbugElegant,
    #[serde(rename = "EXTENDED_V0664_POKEMON_SCATTERBUG_FANCY")]
    ExtendedV0664PokemonScatterbugFancy,
    #[serde(rename = "EXTENDED_V0664_POKEMON_SCATTERBUG_GARDEN")]
    ExtendedV0664PokemonScatterbugGarden,
    #[serde(rename = "EXTENDED_V0664_POKEMON_SCATTERBUG_HIGH_PLAINS")]
    ExtendedV0664PokemonScatterbugHighPlains,
    #[serde(rename = "EXTENDED_V0664_POKEMON_SCATTERBUG_ICY_SNOW")]
    ExtendedV0664PokemonScatterbugIcySnow,
    #[serde(rename = "EXTENDED_V0664_POKEMON_SCATTERBUG_JUNGLE")]
    ExtendedV0664PokemonScatterbugJungle,
    #[serde(rename = "EXTENDED_V0664_POKEMON_SCATTERBUG_MARINE")]
    ExtendedV0664PokemonScatterbugMarine,
    #[serde(rename = "EXTENDED_V0664_POKEMON_SCATTERBUG_MEADOW")]
    ExtendedV0664PokemonScatterbugMeadow,
    #[serde(rename = "EXTENDED_V0664_POKEMON_SCATTERBUG_MODERN")]
    ExtendedV0664PokemonScatterbugModern,
    #[serde(rename = "EXTENDED_V0664_POKEMON_SCATTERBUG_MONSOON")]
    ExtendedV0664PokemonScatterbugMonsoon,
    #[serde(rename = "EXTENDED_V0664_POKEMON_SCATTERBUG_OCEAN")]
    ExtendedV0664PokemonScatterbugOcean,
    #[serde(rename = "EXTENDED_V0664_POKEMON_SCATTERBUG_POKEBALL")]
    ExtendedV0664PokemonScatterbugPokeball,
    #[serde(rename = "EXTENDED_V0664_POKEMON_SCATTERBUG_POLAR")]
    ExtendedV0664PokemonScatterbugPolar,
    #[serde(rename = "EXTENDED_V0664_POKEMON_SCATTERBUG_RIVER")]
    ExtendedV0664PokemonScatterbugRiver,
    #[serde(rename = "EXTENDED_V0664_POKEMON_SCATTERBUG_SANDSTORM")]
    ExtendedV0664PokemonScatterbugSandstorm,
    #[serde(rename = "EXTENDED_V0664_POKEMON_SCATTERBUG_SAVANNA")]
    ExtendedV0664PokemonScatterbugSavanna,
    #[serde(rename = "EXTENDED_V0664_POKEMON_SCATTERBUG_SUN")]
    ExtendedV0664PokemonScatterbugSun,
    #[serde(rename = "EXTENDED_V0664_POKEMON_SCATTERBUG_TUNDRA")]
    ExtendedV0664PokemonScatterbugTundra,
    #[serde(rename = "EXTENDED_V0665_POKEMON_SPEWPA")]
    ExtendedV0665PokemonSpewpa,
    #[serde(rename = "EXTENDED_V0665_POKEMON_SPEWPA_ARCHIPELAGO")]
    ExtendedV0665PokemonSpewpaArchipelago,
    #[serde(rename = "EXTENDED_V0665_POKEMON_SPEWPA_CONTINENTAL")]
    ExtendedV0665PokemonSpewpaContinental,
    #[serde(rename = "EXTENDED_V0665_POKEMON_SPEWPA_ELEGANT")]
    ExtendedV0665PokemonSpewpaElegant,
    #[serde(rename = "EXTENDED_V0665_POKEMON_SPEWPA_FANCY")]
    ExtendedV0665PokemonSpewpaFancy,
    #[serde(rename = "EXTENDED_V0665_POKEMON_SPEWPA_GARDEN")]
    ExtendedV0665PokemonSpewpaGarden,
    #[serde(rename = "EXTENDED_V0665_POKEMON_SPEWPA_HIGH_PLAINS")]
    ExtendedV0665PokemonSpewpaHighPlains,
    #[serde(rename = "EXTENDED_V0665_POKEMON_SPEWPA_ICY_SNOW")]
    ExtendedV0665PokemonSpewpaIcySnow,
    #[serde(rename = "EXTENDED_V0665_POKEMON_SPEWPA_JUNGLE")]
    ExtendedV0665PokemonSpewpaJungle,
    #[serde(rename = "EXTENDED_V0665_POKEMON_SPEWPA_MARINE")]
    ExtendedV0665PokemonSpewpaMarine,
    #[serde(rename = "EXTENDED_V0665_POKEMON_SPEWPA_MEADOW")]
    ExtendedV0665PokemonSpewpaMeadow,
    #[serde(rename = "EXTENDED_V0665_POKEMON_SPEWPA_MODERN")]
    ExtendedV0665PokemonSpewpaModern,
    #[serde(rename = "EXTENDED_V0665_POKEMON_SPEWPA_MONSOON")]
    ExtendedV0665PokemonSpewpaMonsoon,
    #[serde(rename = "EXTENDED_V0665_POKEMON_SPEWPA_OCEAN")]
    ExtendedV0665PokemonSpewpaOcean,
    #[serde(rename = "EXTENDED_V0665_POKEMON_SPEWPA_POKEBALL")]
    ExtendedV0665PokemonSpewpaPokeball,
    #[serde(rename = "EXTENDED_V0665_POKEMON_SPEWPA_POLAR")]
    ExtendedV0665PokemonSpewpaPolar,
    #[serde(rename = "EXTENDED_V0665_POKEMON_SPEWPA_RIVER")]
    ExtendedV0665PokemonSpewpaRiver,
    #[serde(rename = "EXTENDED_V0665_POKEMON_SPEWPA_SANDSTORM")]
    ExtendedV0665PokemonSpewpaSandstorm,
    #[serde(rename = "EXTENDED_V0665_POKEMON_SPEWPA_SAVANNA")]
    ExtendedV0665PokemonSpewpaSavanna,
    #[serde(rename = "EXTENDED_V0665_POKEMON_SPEWPA_SUN")]
    ExtendedV0665PokemonSpewpaSun,
    #[serde(rename = "EXTENDED_V0665_POKEMON_SPEWPA_TUNDRA")]
    ExtendedV0665PokemonSpewpaTundra,
    #[serde(rename = "EXTENDED_V0666_POKEMON_VIVILLON")]
    ExtendedV0666PokemonVivillon,
    #[serde(rename = "EXTENDED_V0666_POKEMON_VIVILLON_ARCHIPELAGO")]
    ExtendedV0666PokemonVivillonArchipelago,
    #[serde(rename = "EXTENDED_V0666_POKEMON_VIVILLON_CONTINENTAL")]
    ExtendedV0666PokemonVivillonContinental,
    #[serde(rename = "EXTENDED_V0666_POKEMON_VIVILLON_ELEGANT")]
    ExtendedV0666PokemonVivillonElegant,
    #[serde(rename = "EXTENDED_V0666_POKEMON_VIVILLON_FANCY")]
    ExtendedV0666PokemonVivillonFancy,
    #[serde(rename = "EXTENDED_V0666_POKEMON_VIVILLON_GARDEN")]
    ExtendedV0666PokemonVivillonGarden,
    #[serde(rename = "EXTENDED_V0666_POKEMON_VIVILLON_HIGH_PLAINS")]
    ExtendedV0666PokemonVivillonHighPlains,
    #[serde(rename = "EXTENDED_V0666_POKEMON_VIVILLON_ICY_SNOW")]
    ExtendedV0666PokemonVivillonIcySnow,
    #[serde(rename = "EXTENDED_V0666_POKEMON_VIVILLON_JUNGLE")]
    ExtendedV0666PokemonVivillonJungle,
    #[serde(rename = "EXTENDED_V0666_POKEMON_VIVILLON_MARINE")]
    ExtendedV0666PokemonVivillonMarine,
    #[serde(rename = "EXTENDED_V0666_POKEMON_VIVILLON_MEADOW")]
    ExtendedV0666PokemonVivillonMeadow,
    #[serde(rename = "EXTENDED_V0666_POKEMON_VIVILLON_MODERN")]
    ExtendedV0666PokemonVivillonModern,
    #[serde(rename = "EXTENDED_V0666_POKEMON_VIVILLON_MONSOON")]
    ExtendedV0666PokemonVivillonMonsoon,
    #[serde(rename = "EXTENDED_V0666_POKEMON_VIVILLON_OCEAN")]
    ExtendedV0666PokemonVivillonOcean,
    #[serde(rename = "EXTENDED_V0666_POKEMON_VIVILLON_POKEBALL")]
    ExtendedV0666PokemonVivillonPokeball,
    #[serde(rename = "EXTENDED_V0666_POKEMON_VIVILLON_POLAR")]
    ExtendedV0666PokemonVivillonPolar,
    #[serde(rename = "EXTENDED_V0666_POKEMON_VIVILLON_RIVER")]
    ExtendedV0666PokemonVivillonRiver,
    #[serde(rename = "EXTENDED_V0666_POKEMON_VIVILLON_SANDSTORM")]
    ExtendedV0666PokemonVivillonSandstorm,
    #[serde(rename = "EXTENDED_V0666_POKEMON_VIVILLON_SAVANNA")]
    ExtendedV0666PokemonVivillonSavanna,
    #[serde(rename = "EXTENDED_V0666_POKEMON_VIVILLON_SUN")]
    ExtendedV0666PokemonVivillonSun,
    #[serde(rename = "EXTENDED_V0666_POKEMON_VIVILLON_TUNDRA")]
    ExtendedV0666PokemonVivillonTundra,
    #[serde(rename = "EXTENDED_V0667_POKEMON_LITLEO")]
    ExtendedV0667PokemonLitleo,
    #[serde(rename = "EXTENDED_V0667_POKEMON_LITLEO_NORMAL")]
    ExtendedV0667PokemonLitleoNormal,
    #[serde(rename = "EXTENDED_V0668_POKEMON_PYROAR")]
    ExtendedV0668PokemonPyroar,
    #[serde(rename = "EXTENDED_V0668_POKEMON_PYROAR_FEMALE")]
    ExtendedV0668PokemonPyroarFemale,
    #[serde(rename = "EXTENDED_V0668_POKEMON_PYROAR_NORMAL")]
    ExtendedV0668PokemonPyroarNormal,
    #[serde(rename = "EXTENDED_V0669_POKEMON_FLABEBE")]
    ExtendedV0669PokemonFlabebe,
    #[serde(rename = "EXTENDED_V0669_POKEMON_FLABEBE_BLUE")]
    ExtendedV0669PokemonFlabebeBlue,
    #[serde(rename = "EXTENDED_V0669_POKEMON_FLABEBE_ORANGE")]
    ExtendedV0669PokemonFlabebeOrange,
    #[serde(rename = "EXTENDED_V0669_POKEMON_FLABEBE_RED")]
    ExtendedV0669PokemonFlabebeRed,
    #[serde(rename = "EXTENDED_V0669_POKEMON_FLABEBE_WHITE")]
    ExtendedV0669PokemonFlabebeWhite,
    #[serde(rename = "EXTENDED_V0669_POKEMON_FLABEBE_YELLOW")]
    ExtendedV0669PokemonFlabebeYellow,
    #[serde(rename = "EXTENDED_V0670_POKEMON_FLOETTE")]
    ExtendedV0670PokemonFloette,
    #[serde(rename = "EXTENDED_V0670_POKEMON_FLOETTE_BLUE")]
    ExtendedV0670PokemonFloetteBlue,
    #[serde(rename = "EXTENDED_V0670_POKEMON_FLOETTE_ORANGE")]
    ExtendedV0670PokemonFloetteOrange,
    #[serde(rename = "EXTENDED_V0670_POKEMON_FLOETTE_RED")]
    ExtendedV0670PokemonFloetteRed,
    #[serde(rename = "EXTENDED_V0670_POKEMON_FLOETTE_WHITE")]
    ExtendedV0670PokemonFloetteWhite,
    #[serde(rename = "EXTENDED_V0670_POKEMON_FLOETTE_YELLOW")]
    ExtendedV0670PokemonFloetteYellow,
    #[serde(rename = "EXTENDED_V0671_POKEMON_FLORGES")]
    ExtendedV0671PokemonFlorges,
    #[serde(rename = "EXTENDED_V0671_POKEMON_FLORGES_BLUE")]
    ExtendedV0671PokemonFlorgesBlue,
    #[serde(rename = "EXTENDED_V0671_POKEMON_FLORGES_ORANGE")]
    ExtendedV0671PokemonFlorgesOrange,
    #[serde(rename = "EXTENDED_V0671_POKEMON_FLORGES_RED")]
    ExtendedV0671PokemonFlorgesRed,
    #[serde(rename = "EXTENDED_V0671_POKEMON_FLORGES_WHITE")]
    ExtendedV0671PokemonFlorgesWhite,
    #[serde(rename = "EXTENDED_V0671_POKEMON_FLORGES_YELLOW")]
    ExtendedV0671PokemonFlorgesYellow,
    #[serde(rename = "EXTENDED_V0672_POKEMON_SKIDDO")]
    ExtendedV0672PokemonSkiddo,
    #[serde(rename = "EXTENDED_V0672_POKEMON_SKIDDO_NORMAL")]
    ExtendedV0672PokemonSkiddoNormal,
    #[serde(rename = "EXTENDED_V0673_POKEMON_GOGOAT")]
    ExtendedV0673PokemonGogoat,
    #[serde(rename = "EXTENDED_V0673_POKEMON_GOGOAT_NORMAL")]
    ExtendedV0673PokemonGogoatNormal,
    #[serde(rename = "EXTENDED_V0674_POKEMON_PANCHAM")]
    ExtendedV0674PokemonPancham,
    #[serde(rename = "EXTENDED_V0674_POKEMON_PANCHAM_NORMAL")]
    ExtendedV0674PokemonPanchamNormal,
    #[serde(rename = "EXTENDED_V0675_POKEMON_PANGORO")]
    ExtendedV0675PokemonPangoro,
    #[serde(rename = "EXTENDED_V0675_POKEMON_PANGORO_NORMAL")]
    ExtendedV0675PokemonPangoroNormal,
    #[serde(rename = "EXTENDED_V0676_POKEMON_FURFROU")]
    ExtendedV0676PokemonFurfrou,
    #[serde(rename = "EXTENDED_V0676_POKEMON_FURFROU_DANDY")]
    ExtendedV0676PokemonFurfrouDandy,
    #[serde(rename = "EXTENDED_V0676_POKEMON_FURFROU_DEBUTANTE")]
    ExtendedV0676PokemonFurfrouDebutante,
    #[serde(rename = "EXTENDED_V0676_POKEMON_FURFROU_DIAMOND")]
    ExtendedV0676PokemonFurfrouDiamond,
    #[serde(rename = "EXTENDED_V0676_POKEMON_FURFROU_HEART")]
    ExtendedV0676PokemonFurfrouHeart,
    #[serde(rename = "EXTENDED_V0676_POKEMON_FURFROU_KABUKI")]
    ExtendedV0676PokemonFurfrouKabuki,
    #[serde(rename = "EXTENDED_V0676_POKEMON_FURFROU_LA_REINE")]
    ExtendedV0676PokemonFurfrouLaReine,
    #[serde(rename = "EXTENDED_V0676_POKEMON_FURFROU_MATRON")]
    ExtendedV0676PokemonFurfrouMatron,
    #[serde(rename = "EXTENDED_V0676_POKEMON_FURFROU_NATURAL")]
    ExtendedV0676PokemonFurfrouNatural,
    #[serde(rename = "EXTENDED_V0676_POKEMON_FURFROU_PHARAOH")]
    ExtendedV0676PokemonFurfrouPharaoh,
    #[serde(rename = "EXTENDED_V0676_POKEMON_FURFROU_STAR")]
    ExtendedV0676PokemonFurfrouStar,
    #[serde(rename = "EXTENDED_V0677_POKEMON_ESPURR")]
    ExtendedV0677PokemonEspurr,
    #[serde(rename = "EXTENDED_V0677_POKEMON_ESPURR_NORMAL")]
    ExtendedV0677PokemonEspurrNormal,
    #[serde(rename = "EXTENDED_V0678_POKEMON_MEOWSTIC")]
    ExtendedV0678PokemonMeowstic,
    #[serde(rename = "EXTENDED_V0678_POKEMON_MEOWSTIC_FEMALE")]
    ExtendedV0678PokemonMeowsticFemale,
    #[serde(rename = "EXTENDED_V0678_POKEMON_MEOWSTIC_NORMAL")]
    ExtendedV0678PokemonMeowsticNormal,
    #[serde(rename = "EXTENDED_V0679_POKEMON_HONEDGE")]
    ExtendedV0679PokemonHonedge,
    #[serde(rename = "EXTENDED_V0679_POKEMON_HONEDGE_NORMAL")]
    ExtendedV0679PokemonHonedgeNormal,
    #[serde(rename = "EXTENDED_V0680_POKEMON_DOUBLADE")]
    ExtendedV0680PokemonDoublade,
    #[serde(rename = "EXTENDED_V0680_POKEMON_DOUBLADE_NORMAL")]
    ExtendedV0680PokemonDoubladeNormal,
    #[serde(rename = "EXTENDED_V0681_POKEMON_AEGISLASH")]
    ExtendedV0681PokemonAegislash,
    #[serde(rename = "EXTENDED_V0681_POKEMON_AEGISLASH_BLADE")]
    ExtendedV0681PokemonAegislashBlade,
    #[serde(rename = "EXTENDED_V0681_POKEMON_AEGISLASH_SHIELD")]
    ExtendedV0681PokemonAegislashShield,
    #[serde(rename = "EXTENDED_V0682_POKEMON_SPRITZEE")]
    ExtendedV0682PokemonSpritzee,
    #[serde(rename = "EXTENDED_V0682_POKEMON_SPRITZEE_NORMAL")]
    ExtendedV0682PokemonSpritzeeNormal,
    #[serde(rename = "EXTENDED_V0683_POKEMON_AROMATISSE")]
    ExtendedV0683PokemonAromatisse,
    #[serde(rename = "EXTENDED_V0683_POKEMON_AROMATISSE_NORMAL")]
    ExtendedV0683PokemonAromatisseNormal,
    #[serde(rename = "EXTENDED_V0684_POKEMON_SWIRLIX")]
    ExtendedV0684PokemonSwirlix,
    #[serde(rename = "EXTENDED_V0684_POKEMON_SWIRLIX_NORMAL")]
    ExtendedV0684PokemonSwirlixNormal,
    #[serde(rename = "EXTENDED_V0685_POKEMON_SLURPUFF")]
    ExtendedV0685PokemonSlurpuff,
    #[serde(rename = "EXTENDED_V0685_POKEMON_SLURPUFF_NORMAL")]
    ExtendedV0685PokemonSlurpuffNormal,
    #[serde(rename = "EXTENDED_V0686_POKEMON_INKAY")]
    ExtendedV0686PokemonInkay,
    #[serde(rename = "EXTENDED_V0686_POKEMON_INKAY_NORMAL")]
    ExtendedV0686PokemonInkayNormal,
    #[serde(rename = "EXTENDED_V0687_POKEMON_MALAMAR")]
    ExtendedV0687PokemonMalamar,
    #[serde(rename = "EXTENDED_V0687_POKEMON_MALAMAR_NORMAL")]
    ExtendedV0687PokemonMalamarNormal,
    #[serde(rename = "EXTENDED_V0688_POKEMON_BINACLE")]
    ExtendedV0688PokemonBinacle,
    #[serde(rename = "EXTENDED_V0688_POKEMON_BINACLE_NORMAL")]
    ExtendedV0688PokemonBinacleNormal,
    #[serde(rename = "EXTENDED_V0689_POKEMON_BARBARACLE")]
    ExtendedV0689PokemonBarbaracle,
    #[serde(rename = "EXTENDED_V0689_POKEMON_BARBARACLE_NORMAL")]
    ExtendedV0689PokemonBarbaracleNormal,
    #[serde(rename = "EXTENDED_V0690_POKEMON_SKRELP")]
    ExtendedV0690PokemonSkrelp,
    #[serde(rename = "EXTENDED_V0690_POKEMON_SKRELP_NORMAL")]
    ExtendedV0690PokemonSkrelpNormal,
    #[serde(rename = "EXTENDED_V0691_POKEMON_DRAGALGE")]
    ExtendedV0691PokemonDragalge,
    #[serde(rename = "EXTENDED_V0691_POKEMON_DRAGALGE_NORMAL")]
    ExtendedV0691PokemonDragalgeNormal,
    #[serde(rename = "EXTENDED_V0692_POKEMON_CLAUNCHER")]
    ExtendedV0692PokemonClauncher,
    #[serde(rename = "EXTENDED_V0692_POKEMON_CLAUNCHER_NORMAL")]
    ExtendedV0692PokemonClauncherNormal,
    #[serde(rename = "EXTENDED_V0693_POKEMON_CLAWITZER")]
    ExtendedV0693PokemonClawitzer,
    #[serde(rename = "EXTENDED_V0693_POKEMON_CLAWITZER_NORMAL")]
    ExtendedV0693PokemonClawitzerNormal,
    #[serde(rename = "EXTENDED_V0694_POKEMON_HELIOPTILE")]
    ExtendedV0694PokemonHelioptile,
    #[serde(rename = "EXTENDED_V0694_POKEMON_HELIOPTILE_NORMAL")]
    ExtendedV0694PokemonHelioptileNormal,
    #[serde(rename = "EXTENDED_V0695_POKEMON_HELIOLISK")]
    ExtendedV0695PokemonHeliolisk,
    #[serde(rename = "EXTENDED_V0695_POKEMON_HELIOLISK_NORMAL")]
    ExtendedV0695PokemonHelioliskNormal,
    #[serde(rename = "EXTENDED_V0696_POKEMON_TYRUNT")]
    ExtendedV0696PokemonTyrunt,
    #[serde(rename = "EXTENDED_V0696_POKEMON_TYRUNT_NORMAL")]
    ExtendedV0696PokemonTyruntNormal,
    #[serde(rename = "EXTENDED_V0697_POKEMON_TYRANTRUM")]
    ExtendedV0697PokemonTyrantrum,
    #[serde(rename = "EXTENDED_V0697_POKEMON_TYRANTRUM_NORMAL")]
    ExtendedV0697PokemonTyrantrumNormal,
    #[serde(rename = "EXTENDED_V0698_POKEMON_AMAURA")]
    ExtendedV0698PokemonAmaura,
    #[serde(rename = "EXTENDED_V0698_POKEMON_AMAURA_NORMAL")]
    ExtendedV0698PokemonAmauraNormal,
    #[serde(rename = "EXTENDED_V0699_POKEMON_AURORUS")]
    ExtendedV0699PokemonAurorus,
    #[serde(rename = "EXTENDED_V0699_POKEMON_AURORUS_NORMAL")]
    ExtendedV0699PokemonAurorusNormal,
    #[serde(rename = "EXTENDED_V0700_POKEMON_SYLVEON")]
    ExtendedV0700PokemonSylveon,
    #[serde(rename = "EXTENDED_V0700_POKEMON_SYLVEON_NORMAL")]
    ExtendedV0700PokemonSylveonNormal,
    #[serde(rename = "EXTENDED_V0701_POKEMON_HAWLUCHA")]
    ExtendedV0701PokemonHawlucha,
    #[serde(rename = "EXTENDED_V0701_POKEMON_HAWLUCHA_NORMAL")]
    ExtendedV0701PokemonHawluchaNormal,
    #[serde(rename = "EXTENDED_V0702_POKEMON_DEDENNE")]
    ExtendedV0702PokemonDedenne,
    #[serde(rename = "EXTENDED_V0702_POKEMON_DEDENNE_NORMAL")]
    ExtendedV0702PokemonDedenneNormal,
    #[serde(rename = "EXTENDED_V0703_POKEMON_CARBINK")]
    ExtendedV0703PokemonCarbink,
    #[serde(rename = "EXTENDED_V0703_POKEMON_CARBINK_NORMAL")]
    ExtendedV0703PokemonCarbinkNormal,
    #[serde(rename = "EXTENDED_V0704_POKEMON_GOOMY")]
    ExtendedV0704PokemonGoomy,
    #[serde(rename = "EXTENDED_V0704_POKEMON_GOOMY_NORMAL")]
    ExtendedV0704PokemonGoomyNormal,
    #[serde(rename = "EXTENDED_V0705_POKEMON_SLIGGOO")]
    ExtendedV0705PokemonSliggoo,
    #[serde(rename = "EXTENDED_V0705_POKEMON_SLIGGOO_HISUIAN")]
    ExtendedV0705PokemonSliggooHisuian,
    #[serde(rename = "EXTENDED_V0705_POKEMON_SLIGGOO_NORMAL")]
    ExtendedV0705PokemonSliggooNormal,
    #[serde(rename = "EXTENDED_V0706_POKEMON_GOODRA")]
    ExtendedV0706PokemonGoodra,
    #[serde(rename = "EXTENDED_V0706_POKEMON_GOODRA_HISUIAN")]
    ExtendedV0706PokemonGoodraHisuian,
    #[serde(rename = "EXTENDED_V0706_POKEMON_GOODRA_NORMAL")]
    ExtendedV0706PokemonGoodraNormal,
    #[serde(rename = "EXTENDED_V0707_POKEMON_KLEFKI")]
    ExtendedV0707PokemonKlefki,
    #[serde(rename = "EXTENDED_V0707_POKEMON_KLEFKI_NORMAL")]
    ExtendedV0707PokemonKlefkiNormal,
    #[serde(rename = "EXTENDED_V0708_POKEMON_PHANTUMP")]
    ExtendedV0708PokemonPhantump,
    #[serde(rename = "EXTENDED_V0708_POKEMON_PHANTUMP_NORMAL")]
    ExtendedV0708PokemonPhantumpNormal,
    #[serde(rename = "EXTENDED_V0709_POKEMON_TREVENANT")]
    ExtendedV0709PokemonTrevenant,
    #[serde(rename = "EXTENDED_V0709_POKEMON_TREVENANT_NORMAL")]
    ExtendedV0709PokemonTrevenantNormal,
    #[serde(rename = "EXTENDED_V0710_POKEMON_PUMPKABOO")]
    ExtendedV0710PokemonPumpkaboo,
    #[serde(rename = "EXTENDED_V0710_POKEMON_PUMPKABOO_AVERAGE")]
    ExtendedV0710PokemonPumpkabooAverage,
    #[serde(rename = "EXTENDED_V0710_POKEMON_PUMPKABOO_LARGE")]
    ExtendedV0710PokemonPumpkabooLarge,
    #[serde(rename = "EXTENDED_V0710_POKEMON_PUMPKABOO_SMALL")]
    ExtendedV0710PokemonPumpkabooSmall,
    #[serde(rename = "EXTENDED_V0710_POKEMON_PUMPKABOO_SUPER")]
    ExtendedV0710PokemonPumpkabooSuper,
    #[serde(rename = "EXTENDED_V0711_POKEMON_GOURGEIST")]
    ExtendedV0711PokemonGourgeist,
    #[serde(rename = "EXTENDED_V0711_POKEMON_GOURGEIST_AVERAGE")]
    ExtendedV0711PokemonGourgeistAverage,
    #[serde(rename = "EXTENDED_V0711_POKEMON_GOURGEIST_LARGE")]
    ExtendedV0711PokemonGourgeistLarge,
    #[serde(rename = "EXTENDED_V0711_POKEMON_GOURGEIST_SMALL")]
    ExtendedV0711PokemonGourgeistSmall,
    #[serde(rename = "EXTENDED_V0711_POKEMON_GOURGEIST_SUPER")]
    ExtendedV0711PokemonGourgeistSuper,
    #[serde(rename = "EXTENDED_V0712_POKEMON_BERGMITE")]
    ExtendedV0712PokemonBergmite,
    #[serde(rename = "EXTENDED_V0712_POKEMON_BERGMITE_NORMAL")]
    ExtendedV0712PokemonBergmiteNormal,
    #[serde(rename = "EXTENDED_V0713_POKEMON_AVALUGG")]
    ExtendedV0713PokemonAvalugg,
    #[serde(rename = "EXTENDED_V0713_POKEMON_AVALUGG_HISUIAN")]
    ExtendedV0713PokemonAvaluggHisuian,
    #[serde(rename = "EXTENDED_V0713_POKEMON_AVALUGG_NORMAL")]
    ExtendedV0713PokemonAvaluggNormal,
    #[serde(rename = "EXTENDED_V0714_POKEMON_NOIBAT")]
    ExtendedV0714PokemonNoibat,
    #[serde(rename = "EXTENDED_V0714_POKEMON_NOIBAT_NORMAL")]
    ExtendedV0714PokemonNoibatNormal,
    #[serde(rename = "EXTENDED_V0715_POKEMON_NOIVERN")]
    ExtendedV0715PokemonNoivern,
    #[serde(rename = "EXTENDED_V0715_POKEMON_NOIVERN_NORMAL")]
    ExtendedV0715PokemonNoivernNormal,
    #[serde(rename = "EXTENDED_V0716_POKEMON_XERNEAS")]
    ExtendedV0716PokemonXerneas,
    #[serde(rename = "EXTENDED_V0716_POKEMON_XERNEAS_NORMAL")]
    ExtendedV0716PokemonXerneasNormal,
    #[serde(rename = "EXTENDED_V0717_POKEMON_YVELTAL")]
    ExtendedV0717PokemonYveltal,
    #[serde(rename = "EXTENDED_V0717_POKEMON_YVELTAL_NORMAL")]
    ExtendedV0717PokemonYveltalNormal,
    #[serde(rename = "EXTENDED_V0718_POKEMON_ZYGARDE")]
    ExtendedV0718PokemonZygarde,
    #[serde(rename = "EXTENDED_V0718_POKEMON_ZYGARDE_COMPLETE")]
    ExtendedV0718PokemonZygardeComplete,
    #[serde(rename = "EXTENDED_V0718_POKEMON_ZYGARDE_COMPLETE_FIFTY_PERCENT")]
    ExtendedV0718PokemonZygardeCompleteFiftyPercent,
    #[serde(rename = "EXTENDED_V0718_POKEMON_ZYGARDE_COMPLETE_TEN_PERCENT")]
    ExtendedV0718PokemonZygardeCompleteTenPercent,
    #[serde(rename = "EXTENDED_V0718_POKEMON_ZYGARDE_FIFTY_PERCENT")]
    ExtendedV0718PokemonZygardeFiftyPercent,
    #[serde(rename = "EXTENDED_V0718_POKEMON_ZYGARDE_TEN_PERCENT")]
    ExtendedV0718PokemonZygardeTenPercent,
    #[serde(rename = "EXTENDED_V0719_POKEMON_DIANCIE")]
    ExtendedV0719PokemonDiancie,
    #[serde(rename = "EXTENDED_V0719_POKEMON_DIANCIE_NORMAL")]
    ExtendedV0719PokemonDiancieNormal,
    #[serde(rename = "EXTENDED_V0720_POKEMON_HOOPA")]
    ExtendedV0720PokemonHoopa,
    #[serde(rename = "EXTENDED_V0720_POKEMON_HOOPA_CONFINED")]
    ExtendedV0720PokemonHoopaConfined,
    #[serde(rename = "EXTENDED_V0720_POKEMON_HOOPA_UNBOUND")]
    ExtendedV0720PokemonHoopaUnbound,
    #[serde(rename = "EXTENDED_V0721_POKEMON_VOLCANION")]
    ExtendedV0721PokemonVolcanion,
    #[serde(rename = "EXTENDED_V0721_POKEMON_VOLCANION_NORMAL")]
    ExtendedV0721PokemonVolcanionNormal,
    #[serde(rename = "EXTENDED_V0722_POKEMON_ROWLET")]
    ExtendedV0722PokemonRowlet,
    #[serde(rename = "EXTENDED_V0722_POKEMON_ROWLET_NORMAL")]
    ExtendedV0722PokemonRowletNormal,
    #[serde(rename = "EXTENDED_V0723_POKEMON_DARTRIX")]
    ExtendedV0723PokemonDartrix,
    #[serde(rename = "EXTENDED_V0723_POKEMON_DARTRIX_NORMAL")]
    ExtendedV0723PokemonDartrixNormal,
    #[serde(rename = "EXTENDED_V0724_POKEMON_DECIDUEYE")]
    ExtendedV0724PokemonDecidueye,
    #[serde(rename = "EXTENDED_V0724_POKEMON_DECIDUEYE_HISUIAN")]
    ExtendedV0724PokemonDecidueyeHisuian,
    #[serde(rename = "EXTENDED_V0724_POKEMON_DECIDUEYE_NORMAL")]
    ExtendedV0724PokemonDecidueyeNormal,
    #[serde(rename = "EXTENDED_V0725_POKEMON_LITTEN")]
    ExtendedV0725PokemonLitten,
    #[serde(rename = "EXTENDED_V0725_POKEMON_LITTEN_NORMAL")]
    ExtendedV0725PokemonLittenNormal,
    #[serde(rename = "EXTENDED_V0726_POKEMON_TORRACAT")]
    ExtendedV0726PokemonTorracat,
    #[serde(rename = "EXTENDED_V0726_POKEMON_TORRACAT_NORMAL")]
    ExtendedV0726PokemonTorracatNormal,
    #[serde(rename = "EXTENDED_V0727_POKEMON_INCINEROAR")]
    ExtendedV0727PokemonIncineroar,
    #[serde(rename = "EXTENDED_V0727_POKEMON_INCINEROAR_NORMAL")]
    ExtendedV0727PokemonIncineroarNormal,
    #[serde(rename = "EXTENDED_V0728_POKEMON_POPPLIO")]
    ExtendedV0728PokemonPopplio,
    #[serde(rename = "EXTENDED_V0728_POKEMON_POPPLIO_NORMAL")]
    ExtendedV0728PokemonPopplioNormal,
    #[serde(rename = "EXTENDED_V0729_POKEMON_BRIONNE")]
    ExtendedV0729PokemonBrionne,
    #[serde(rename = "EXTENDED_V0729_POKEMON_BRIONNE_NORMAL")]
    ExtendedV0729PokemonBrionneNormal,
    #[serde(rename = "EXTENDED_V0730_POKEMON_PRIMARINA")]
    ExtendedV0730PokemonPrimarina,
    #[serde(rename = "EXTENDED_V0730_POKEMON_PRIMARINA_NORMAL")]
    ExtendedV0730PokemonPrimarinaNormal,
    #[serde(rename = "EXTENDED_V0731_POKEMON_PIKIPEK")]
    ExtendedV0731PokemonPikipek,
    #[serde(rename = "EXTENDED_V0731_POKEMON_PIKIPEK_NORMAL")]
    ExtendedV0731PokemonPikipekNormal,
    #[serde(rename = "EXTENDED_V0732_POKEMON_TRUMBEAK")]
    ExtendedV0732PokemonTrumbeak,
    #[serde(rename = "EXTENDED_V0732_POKEMON_TRUMBEAK_NORMAL")]
    ExtendedV0732PokemonTrumbeakNormal,
    #[serde(rename = "EXTENDED_V0733_POKEMON_TOUCANNON")]
    ExtendedV0733PokemonToucannon,
    #[serde(rename = "EXTENDED_V0733_POKEMON_TOUCANNON_NORMAL")]
    ExtendedV0733PokemonToucannonNormal,
    #[serde(rename = "EXTENDED_V0734_POKEMON_YUNGOOS")]
    ExtendedV0734PokemonYungoos,
    #[serde(rename = "EXTENDED_V0734_POKEMON_YUNGOOS_NORMAL")]
    ExtendedV0734PokemonYungoosNormal,
    #[serde(rename = "EXTENDED_V0735_POKEMON_GUMSHOOS")]
    ExtendedV0735PokemonGumshoos,
    #[serde(rename = "EXTENDED_V0735_POKEMON_GUMSHOOS_NORMAL")]
    ExtendedV0735PokemonGumshoosNormal,
    #[serde(rename = "EXTENDED_V0736_POKEMON_GRUBBIN")]
    ExtendedV0736PokemonGrubbin,
    #[serde(rename = "EXTENDED_V0736_POKEMON_GRUBBIN_NORMAL")]
    ExtendedV0736PokemonGrubbinNormal,
    #[serde(rename = "EXTENDED_V0737_POKEMON_CHARJABUG")]
    ExtendedV0737PokemonCharjabug,
    #[serde(rename = "EXTENDED_V0737_POKEMON_CHARJABUG_NORMAL")]
    ExtendedV0737PokemonCharjabugNormal,
    #[serde(rename = "EXTENDED_V0737_POKEMON_CHARJABUG_WINTER_2025")]
    ExtendedV0737PokemonCharjabugWinter2025,
    #[serde(rename = "EXTENDED_V0738_POKEMON_VIKAVOLT")]
    ExtendedV0738PokemonVikavolt,
    #[serde(rename = "EXTENDED_V0738_POKEMON_VIKAVOLT_NORMAL")]
    ExtendedV0738PokemonVikavoltNormal,
    #[serde(rename = "EXTENDED_V0738_POKEMON_VIKAVOLT_WINTER_2025")]
    ExtendedV0738PokemonVikavoltWinter2025,
    #[serde(rename = "EXTENDED_V0739_POKEMON_CRABRAWLER")]
    ExtendedV0739PokemonCrabrawler,
    #[serde(rename = "EXTENDED_V0739_POKEMON_CRABRAWLER_NORMAL")]
    ExtendedV0739PokemonCrabrawlerNormal,
    #[serde(rename = "EXTENDED_V0740_POKEMON_CRABOMINABLE")]
    ExtendedV0740PokemonCrabominable,
    #[serde(rename = "EXTENDED_V0740_POKEMON_CRABOMINABLE_NORMAL")]
    ExtendedV0740PokemonCrabominableNormal,
    #[serde(rename = "EXTENDED_V0741_POKEMON_ORICORIO")]
    ExtendedV0741PokemonOricorio,
    #[serde(rename = "EXTENDED_V0741_POKEMON_ORICORIO_BAILE")]
    ExtendedV0741PokemonOricorioBaile,
    #[serde(rename = "EXTENDED_V0741_POKEMON_ORICORIO_PAU")]
    ExtendedV0741PokemonOricorioPau,
    #[serde(rename = "EXTENDED_V0741_POKEMON_ORICORIO_POMPOM")]
    ExtendedV0741PokemonOricorioPompom,
    #[serde(rename = "EXTENDED_V0741_POKEMON_ORICORIO_SENSU")]
    ExtendedV0741PokemonOricorioSensu,
    #[serde(rename = "EXTENDED_V0742_POKEMON_CUTIEFLY")]
    ExtendedV0742PokemonCutiefly,
    #[serde(rename = "EXTENDED_V0742_POKEMON_CUTIEFLY_NORMAL")]
    ExtendedV0742PokemonCutieflyNormal,
    #[serde(rename = "EXTENDED_V0743_POKEMON_RIBOMBEE")]
    ExtendedV0743PokemonRibombee,
    #[serde(rename = "EXTENDED_V0743_POKEMON_RIBOMBEE_NORMAL")]
    ExtendedV0743PokemonRibombeeNormal,
    #[serde(rename = "EXTENDED_V0744_POKEMON_ROCKRUFF")]
    ExtendedV0744PokemonRockruff,
    #[serde(rename = "EXTENDED_V0744_POKEMON_ROCKRUFF_DUSK")]
    ExtendedV0744PokemonRockruffDusk,
    #[serde(rename = "EXTENDED_V0744_POKEMON_ROCKRUFF_NORMAL")]
    ExtendedV0744PokemonRockruffNormal,
    #[serde(rename = "EXTENDED_V0745_POKEMON_LYCANROC")]
    ExtendedV0745PokemonLycanroc,
    #[serde(rename = "EXTENDED_V0745_POKEMON_LYCANROC_DUSK")]
    ExtendedV0745PokemonLycanrocDusk,
    #[serde(rename = "EXTENDED_V0745_POKEMON_LYCANROC_MIDDAY")]
    ExtendedV0745PokemonLycanrocMidday,
    #[serde(rename = "EXTENDED_V0745_POKEMON_LYCANROC_MIDNIGHT")]
    ExtendedV0745PokemonLycanrocMidnight,
    #[serde(rename = "EXTENDED_V0746_POKEMON_WISHIWASHI")]
    ExtendedV0746PokemonWishiwashi,
    #[serde(rename = "EXTENDED_V0746_POKEMON_WISHIWASHI_SCHOOL")]
    ExtendedV0746PokemonWishiwashiSchool,
    #[serde(rename = "EXTENDED_V0746_POKEMON_WISHIWASHI_SOLO")]
    ExtendedV0746PokemonWishiwashiSolo,
    #[serde(rename = "EXTENDED_V0747_POKEMON_MAREANIE")]
    ExtendedV0747PokemonMareanie,
    #[serde(rename = "EXTENDED_V0747_POKEMON_MAREANIE_NORMAL")]
    ExtendedV0747PokemonMareanieNormal,
    #[serde(rename = "EXTENDED_V0748_POKEMON_TOXAPEX")]
    ExtendedV0748PokemonToxapex,
    #[serde(rename = "EXTENDED_V0748_POKEMON_TOXAPEX_NORMAL")]
    ExtendedV0748PokemonToxapexNormal,
    #[serde(rename = "EXTENDED_V0749_POKEMON_MUDBRAY")]
    ExtendedV0749PokemonMudbray,
    #[serde(rename = "EXTENDED_V0749_POKEMON_MUDBRAY_NORMAL")]
    ExtendedV0749PokemonMudbrayNormal,
    #[serde(rename = "EXTENDED_V0750_POKEMON_MUDSDALE")]
    ExtendedV0750PokemonMudsdale,
    #[serde(rename = "EXTENDED_V0750_POKEMON_MUDSDALE_NORMAL")]
    ExtendedV0750PokemonMudsdaleNormal,
    #[serde(rename = "EXTENDED_V0751_POKEMON_DEWPIDER")]
    ExtendedV0751PokemonDewpider,
    #[serde(rename = "EXTENDED_V0751_POKEMON_DEWPIDER_NORMAL")]
    ExtendedV0751PokemonDewpiderNormal,
    #[serde(rename = "EXTENDED_V0752_POKEMON_ARAQUANID")]
    ExtendedV0752PokemonAraquanid,
    #[serde(rename = "EXTENDED_V0752_POKEMON_ARAQUANID_NORMAL")]
    ExtendedV0752PokemonAraquanidNormal,
    #[serde(rename = "EXTENDED_V0753_POKEMON_FOMANTIS")]
    ExtendedV0753PokemonFomantis,
    #[serde(rename = "EXTENDED_V0753_POKEMON_FOMANTIS_NORMAL")]
    ExtendedV0753PokemonFomantisNormal,
    #[serde(rename = "EXTENDED_V0754_POKEMON_LURANTIS")]
    ExtendedV0754PokemonLurantis,
    #[serde(rename = "EXTENDED_V0754_POKEMON_LURANTIS_NORMAL")]
    ExtendedV0754PokemonLurantisNormal,
    #[serde(rename = "EXTENDED_V0755_POKEMON_MORELULL")]
    ExtendedV0755PokemonMorelull,
    #[serde(rename = "EXTENDED_V0755_POKEMON_MORELULL_NORMAL")]
    ExtendedV0755PokemonMorelullNormal,
    #[serde(rename = "EXTENDED_V0756_POKEMON_SHIINOTIC")]
    ExtendedV0756PokemonShiinotic,
    #[serde(rename = "EXTENDED_V0756_POKEMON_SHIINOTIC_NORMAL")]
    ExtendedV0756PokemonShiinoticNormal,
    #[serde(rename = "EXTENDED_V0757_POKEMON_SALANDIT")]
    ExtendedV0757PokemonSalandit,
    #[serde(rename = "EXTENDED_V0757_POKEMON_SALANDIT_NORMAL")]
    ExtendedV0757PokemonSalanditNormal,
    #[serde(rename = "EXTENDED_V0758_POKEMON_SALAZZLE")]
    ExtendedV0758PokemonSalazzle,
    #[serde(rename = "EXTENDED_V0758_POKEMON_SALAZZLE_NORMAL")]
    ExtendedV0758PokemonSalazzleNormal,
    #[serde(rename = "EXTENDED_V0759_POKEMON_STUFFUL")]
    ExtendedV0759PokemonStufful,
    #[serde(rename = "EXTENDED_V0759_POKEMON_STUFFUL_NORMAL")]
    ExtendedV0759PokemonStuffulNormal,
    #[serde(rename = "EXTENDED_V0760_POKEMON_BEWEAR")]
    ExtendedV0760PokemonBewear,
    #[serde(rename = "EXTENDED_V0760_POKEMON_BEWEAR_NORMAL")]
    ExtendedV0760PokemonBewearNormal,
    #[serde(rename = "EXTENDED_V0760_POKEMON_BEWEAR_WILDAREA_2025")]
    ExtendedV0760PokemonBewearWildarea2025,
    #[serde(rename = "EXTENDED_V0761_POKEMON_BOUNSWEET")]
    ExtendedV0761PokemonBounsweet,
    #[serde(rename = "EXTENDED_V0761_POKEMON_BOUNSWEET_NORMAL")]
    ExtendedV0761PokemonBounsweetNormal,
    #[serde(rename = "EXTENDED_V0762_POKEMON_STEENEE")]
    ExtendedV0762PokemonSteenee,
    #[serde(rename = "EXTENDED_V0762_POKEMON_STEENEE_NORMAL")]
    ExtendedV0762PokemonSteeneeNormal,
    #[serde(rename = "EXTENDED_V0763_POKEMON_TSAREENA")]
    ExtendedV0763PokemonTsareena,
    #[serde(rename = "EXTENDED_V0763_POKEMON_TSAREENA_NORMAL")]
    ExtendedV0763PokemonTsareenaNormal,
    #[serde(rename = "EXTENDED_V0764_POKEMON_COMFEY")]
    ExtendedV0764PokemonComfey,
    #[serde(rename = "EXTENDED_V0764_POKEMON_COMFEY_NORMAL")]
    ExtendedV0764PokemonComfeyNormal,
    #[serde(rename = "EXTENDED_V0765_POKEMON_ORANGURU")]
    ExtendedV0765PokemonOranguru,
    #[serde(rename = "EXTENDED_V0765_POKEMON_ORANGURU_NORMAL")]
    ExtendedV0765PokemonOranguruNormal,
    #[serde(rename = "EXTENDED_V0766_POKEMON_PASSIMIAN")]
    ExtendedV0766PokemonPassimian,
    #[serde(rename = "EXTENDED_V0766_POKEMON_PASSIMIAN_NORMAL")]
    ExtendedV0766PokemonPassimianNormal,
    #[serde(rename = "EXTENDED_V0767_POKEMON_WIMPOD")]
    ExtendedV0767PokemonWimpod,
    #[serde(rename = "EXTENDED_V0767_POKEMON_WIMPOD_NORMAL")]
    ExtendedV0767PokemonWimpodNormal,
    #[serde(rename = "EXTENDED_V0768_POKEMON_GOLISOPOD")]
    ExtendedV0768PokemonGolisopod,
    #[serde(rename = "EXTENDED_V0768_POKEMON_GOLISOPOD_NORMAL")]
    ExtendedV0768PokemonGolisopodNormal,
    #[serde(rename = "EXTENDED_V0769_POKEMON_SANDYGAST")]
    ExtendedV0769PokemonSandygast,
    #[serde(rename = "EXTENDED_V0769_POKEMON_SANDYGAST_NORMAL")]
    ExtendedV0769PokemonSandygastNormal,
    #[serde(rename = "EXTENDED_V0770_POKEMON_PALOSSAND")]
    ExtendedV0770PokemonPalossand,
    #[serde(rename = "EXTENDED_V0770_POKEMON_PALOSSAND_NORMAL")]
    ExtendedV0770PokemonPalossandNormal,
    #[serde(rename = "EXTENDED_V0771_POKEMON_PYUKUMUKU")]
    ExtendedV0771PokemonPyukumuku,
    #[serde(rename = "EXTENDED_V0771_POKEMON_PYUKUMUKU_NORMAL")]
    ExtendedV0771PokemonPyukumukuNormal,
    #[serde(rename = "EXTENDED_V0772_POKEMON_TYPE_NULL")]
    ExtendedV0772PokemonTypeNull,
    #[serde(rename = "EXTENDED_V0772_POKEMON_TYPE_NULL_NORMAL")]
    ExtendedV0772PokemonTypeNullNormal,
    #[serde(rename = "EXTENDED_V0773_POKEMON_SILVALLY")]
    ExtendedV0773PokemonSilvally,
    #[serde(rename = "EXTENDED_V0773_POKEMON_SILVALLY_BUG")]
    ExtendedV0773PokemonSilvallyBug,
    #[serde(rename = "EXTENDED_V0773_POKEMON_SILVALLY_DARK")]
    ExtendedV0773PokemonSilvallyDark,
    #[serde(rename = "EXTENDED_V0773_POKEMON_SILVALLY_DRAGON")]
    ExtendedV0773PokemonSilvallyDragon,
    #[serde(rename = "EXTENDED_V0773_POKEMON_SILVALLY_ELECTRIC")]
    ExtendedV0773PokemonSilvallyElectric,
    #[serde(rename = "EXTENDED_V0773_POKEMON_SILVALLY_FAIRY")]
    ExtendedV0773PokemonSilvallyFairy,
    #[serde(rename = "EXTENDED_V0773_POKEMON_SILVALLY_FIGHTING")]
    ExtendedV0773PokemonSilvallyFighting,
    #[serde(rename = "EXTENDED_V0773_POKEMON_SILVALLY_FIRE")]
    ExtendedV0773PokemonSilvallyFire,
    #[serde(rename = "EXTENDED_V0773_POKEMON_SILVALLY_FLYING")]
    ExtendedV0773PokemonSilvallyFlying,
    #[serde(rename = "EXTENDED_V0773_POKEMON_SILVALLY_GHOST")]
    ExtendedV0773PokemonSilvallyGhost,
    #[serde(rename = "EXTENDED_V0773_POKEMON_SILVALLY_GRASS")]
    ExtendedV0773PokemonSilvallyGrass,
    #[serde(rename = "EXTENDED_V0773_POKEMON_SILVALLY_GROUND")]
    ExtendedV0773PokemonSilvallyGround,
    #[serde(rename = "EXTENDED_V0773_POKEMON_SILVALLY_ICE")]
    ExtendedV0773PokemonSilvallyIce,
    #[serde(rename = "EXTENDED_V0773_POKEMON_SILVALLY_NORMAL")]
    ExtendedV0773PokemonSilvallyNormal,
    #[serde(rename = "EXTENDED_V0773_POKEMON_SILVALLY_POISON")]
    ExtendedV0773PokemonSilvallyPoison,
    #[serde(rename = "EXTENDED_V0773_POKEMON_SILVALLY_PSYCHIC")]
    ExtendedV0773PokemonSilvallyPsychic,
    #[serde(rename = "EXTENDED_V0773_POKEMON_SILVALLY_ROCK")]
    ExtendedV0773PokemonSilvallyRock,
    #[serde(rename = "EXTENDED_V0773_POKEMON_SILVALLY_STEEL")]
    ExtendedV0773PokemonSilvallySteel,
    #[serde(rename = "EXTENDED_V0773_POKEMON_SILVALLY_WATER")]
    ExtendedV0773PokemonSilvallyWater,
    #[serde(rename = "EXTENDED_V0774_POKEMON_MINIOR")]
    ExtendedV0774PokemonMinior,
    #[serde(rename = "EXTENDED_V0774_POKEMON_MINIOR_BLUE")]
    ExtendedV0774PokemonMiniorBlue,
    #[serde(rename = "EXTENDED_V0774_POKEMON_MINIOR_GREEN")]
    ExtendedV0774PokemonMiniorGreen,
    #[serde(rename = "EXTENDED_V0774_POKEMON_MINIOR_INDIGO")]
    ExtendedV0774PokemonMiniorIndigo,
    #[serde(rename = "EXTENDED_V0774_POKEMON_MINIOR_ORANGE")]
    ExtendedV0774PokemonMiniorOrange,
    #[serde(rename = "EXTENDED_V0774_POKEMON_MINIOR_RED")]
    ExtendedV0774PokemonMiniorRed,
    #[serde(rename = "EXTENDED_V0774_POKEMON_MINIOR_VIOLET")]
    ExtendedV0774PokemonMiniorViolet,
    #[serde(rename = "EXTENDED_V0774_POKEMON_MINIOR_YELLOW")]
    ExtendedV0774PokemonMiniorYellow,
    #[serde(rename = "EXTENDED_V0775_POKEMON_KOMALA")]
    ExtendedV0775PokemonKomala,
    #[serde(rename = "EXTENDED_V0775_POKEMON_KOMALA_NORMAL")]
    ExtendedV0775PokemonKomalaNormal,
    #[serde(rename = "EXTENDED_V0776_POKEMON_TURTONATOR")]
    ExtendedV0776PokemonTurtonator,
    #[serde(rename = "EXTENDED_V0776_POKEMON_TURTONATOR_NORMAL")]
    ExtendedV0776PokemonTurtonatorNormal,
    #[serde(rename = "EXTENDED_V0777_POKEMON_TOGEDEMARU")]
    ExtendedV0777PokemonTogedemaru,
    #[serde(rename = "EXTENDED_V0777_POKEMON_TOGEDEMARU_NORMAL")]
    ExtendedV0777PokemonTogedemaruNormal,
    #[serde(rename = "EXTENDED_V0778_POKEMON_MIMIKYU")]
    ExtendedV0778PokemonMimikyu,
    #[serde(rename = "EXTENDED_V0778_POKEMON_MIMIKYU_BUSTED")]
    ExtendedV0778PokemonMimikyuBusted,
    #[serde(rename = "EXTENDED_V0778_POKEMON_MIMIKYU_DISGUISED")]
    ExtendedV0778PokemonMimikyuDisguised,
    #[serde(rename = "EXTENDED_V0779_POKEMON_BRUXISH")]
    ExtendedV0779PokemonBruxish,
    #[serde(rename = "EXTENDED_V0779_POKEMON_BRUXISH_NORMAL")]
    ExtendedV0779PokemonBruxishNormal,
    #[serde(rename = "EXTENDED_V0780_POKEMON_DRAMPA")]
    ExtendedV0780PokemonDrampa,
    #[serde(rename = "EXTENDED_V0780_POKEMON_DRAMPA_NORMAL")]
    ExtendedV0780PokemonDrampaNormal,
    #[serde(rename = "EXTENDED_V0781_POKEMON_DHELMISE")]
    ExtendedV0781PokemonDhelmise,
    #[serde(rename = "EXTENDED_V0781_POKEMON_DHELMISE_NORMAL")]
    ExtendedV0781PokemonDhelmiseNormal,
    #[serde(rename = "EXTENDED_V0782_POKEMON_JANGMO_O")]
    ExtendedV0782PokemonJangmoO,
    #[serde(rename = "EXTENDED_V0782_POKEMON_JANGMO_O_NORMAL")]
    ExtendedV0782PokemonJangmoONormal,
    #[serde(rename = "EXTENDED_V0783_POKEMON_HAKAMO_O")]
    ExtendedV0783PokemonHakamoO,
    #[serde(rename = "EXTENDED_V0783_POKEMON_HAKAMO_O_NORMAL")]
    ExtendedV0783PokemonHakamoONormal,
    #[serde(rename = "EXTENDED_V0784_POKEMON_KOMMO_O")]
    ExtendedV0784PokemonKommoO,
    #[serde(rename = "EXTENDED_V0784_POKEMON_KOMMO_O_NORMAL")]
    ExtendedV0784PokemonKommoONormal,
    #[serde(rename = "EXTENDED_V0785_POKEMON_TAPU_KOKO")]
    ExtendedV0785PokemonTapuKoko,
    #[serde(rename = "EXTENDED_V0785_POKEMON_TAPU_KOKO_NORMAL")]
    ExtendedV0785PokemonTapuKokoNormal,
    #[serde(rename = "EXTENDED_V0786_POKEMON_TAPU_LELE")]
    ExtendedV0786PokemonTapuLele,
    #[serde(rename = "EXTENDED_V0786_POKEMON_TAPU_LELE_NORMAL")]
    ExtendedV0786PokemonTapuLeleNormal,
    #[serde(rename = "EXTENDED_V0787_POKEMON_TAPU_BULU")]
    ExtendedV0787PokemonTapuBulu,
    #[serde(rename = "EXTENDED_V0787_POKEMON_TAPU_BULU_NORMAL")]
    ExtendedV0787PokemonTapuBuluNormal,
    #[serde(rename = "EXTENDED_V0788_POKEMON_TAPU_FINI")]
    ExtendedV0788PokemonTapuFini,
    #[serde(rename = "EXTENDED_V0788_POKEMON_TAPU_FINI_NORMAL")]
    ExtendedV0788PokemonTapuFiniNormal,
    #[serde(rename = "EXTENDED_V0789_POKEMON_COSMOG")]
    ExtendedV0789PokemonCosmog,
    #[serde(rename = "EXTENDED_V0789_POKEMON_COSMOG_NORMAL")]
    ExtendedV0789PokemonCosmogNormal,
    #[serde(rename = "EXTENDED_V0790_POKEMON_COSMOEM")]
    ExtendedV0790PokemonCosmoem,
    #[serde(rename = "EXTENDED_V0790_POKEMON_COSMOEM_NORMAL")]
    ExtendedV0790PokemonCosmoemNormal,
    #[serde(rename = "EXTENDED_V0791_POKEMON_SOLGALEO")]
    ExtendedV0791PokemonSolgaleo,
    #[serde(rename = "EXTENDED_V0791_POKEMON_SOLGALEO_NORMAL")]
    ExtendedV0791PokemonSolgaleoNormal,
    #[serde(rename = "EXTENDED_V0792_POKEMON_LUNALA")]
    ExtendedV0792PokemonLunala,
    #[serde(rename = "EXTENDED_V0792_POKEMON_LUNALA_NORMAL")]
    ExtendedV0792PokemonLunalaNormal,
    #[serde(rename = "EXTENDED_V0793_POKEMON_NIHILEGO")]
    ExtendedV0793PokemonNihilego,
    #[serde(rename = "EXTENDED_V0793_POKEMON_NIHILEGO_NORMAL")]
    ExtendedV0793PokemonNihilegoNormal,
    #[serde(rename = "EXTENDED_V0794_POKEMON_BUZZWOLE")]
    ExtendedV0794PokemonBuzzwole,
    #[serde(rename = "EXTENDED_V0794_POKEMON_BUZZWOLE_NORMAL")]
    ExtendedV0794PokemonBuzzwoleNormal,
    #[serde(rename = "EXTENDED_V0795_POKEMON_PHEROMOSA")]
    ExtendedV0795PokemonPheromosa,
    #[serde(rename = "EXTENDED_V0795_POKEMON_PHEROMOSA_NORMAL")]
    ExtendedV0795PokemonPheromosaNormal,
    #[serde(rename = "EXTENDED_V0796_POKEMON_XURKITREE")]
    ExtendedV0796PokemonXurkitree,
    #[serde(rename = "EXTENDED_V0796_POKEMON_XURKITREE_NORMAL")]
    ExtendedV0796PokemonXurkitreeNormal,
    #[serde(rename = "EXTENDED_V0797_POKEMON_CELESTEELA")]
    ExtendedV0797PokemonCelesteela,
    #[serde(rename = "EXTENDED_V0797_POKEMON_CELESTEELA_NORMAL")]
    ExtendedV0797PokemonCelesteelaNormal,
    #[serde(rename = "EXTENDED_V0798_POKEMON_KARTANA")]
    ExtendedV0798PokemonKartana,
    #[serde(rename = "EXTENDED_V0798_POKEMON_KARTANA_NORMAL")]
    ExtendedV0798PokemonKartanaNormal,
    #[serde(rename = "EXTENDED_V0799_POKEMON_GUZZLORD")]
    ExtendedV0799PokemonGuzzlord,
    #[serde(rename = "EXTENDED_V0799_POKEMON_GUZZLORD_NORMAL")]
    ExtendedV0799PokemonGuzzlordNormal,
    #[serde(rename = "EXTENDED_V0800_POKEMON_NECROZMA")]
    ExtendedV0800PokemonNecrozma,
    #[serde(rename = "EXTENDED_V0800_POKEMON_NECROZMA_DAWN_WINGS")]
    ExtendedV0800PokemonNecrozmaDawnWings,
    #[serde(rename = "EXTENDED_V0800_POKEMON_NECROZMA_DUSK_MANE")]
    ExtendedV0800PokemonNecrozmaDuskMane,
    #[serde(rename = "EXTENDED_V0800_POKEMON_NECROZMA_NORMAL")]
    ExtendedV0800PokemonNecrozmaNormal,
    #[serde(rename = "EXTENDED_V0800_POKEMON_NECROZMA_ULTRA")]
    ExtendedV0800PokemonNecrozmaUltra,
    #[serde(rename = "EXTENDED_V0801_POKEMON_MAGEARNA")]
    ExtendedV0801PokemonMagearna,
    #[serde(rename = "EXTENDED_V0801_POKEMON_MAGEARNA_NORMAL")]
    ExtendedV0801PokemonMagearnaNormal,
    #[serde(rename = "EXTENDED_V0801_POKEMON_MAGEARNA_ORIGINAL_COLOR")]
    ExtendedV0801PokemonMagearnaOriginalColor,
    #[serde(rename = "EXTENDED_V0802_POKEMON_MARSHADOW")]
    ExtendedV0802PokemonMarshadow,
    #[serde(rename = "EXTENDED_V0802_POKEMON_MARSHADOW_NORMAL")]
    ExtendedV0802PokemonMarshadowNormal,
    #[serde(rename = "EXTENDED_V0803_POKEMON_POIPOLE")]
    ExtendedV0803PokemonPoipole,
    #[serde(rename = "EXTENDED_V0803_POKEMON_POIPOLE_NORMAL")]
    ExtendedV0803PokemonPoipoleNormal,
    #[serde(rename = "EXTENDED_V0804_POKEMON_NAGANADEL")]
    ExtendedV0804PokemonNaganadel,
    #[serde(rename = "EXTENDED_V0804_POKEMON_NAGANADEL_NORMAL")]
    ExtendedV0804PokemonNaganadelNormal,
    #[serde(rename = "EXTENDED_V0805_POKEMON_STAKATAKA")]
    ExtendedV0805PokemonStakataka,
    #[serde(rename = "EXTENDED_V0805_POKEMON_STAKATAKA_NORMAL")]
    ExtendedV0805PokemonStakatakaNormal,
    #[serde(rename = "EXTENDED_V0806_POKEMON_BLACEPHALON")]
    ExtendedV0806PokemonBlacephalon,
    #[serde(rename = "EXTENDED_V0806_POKEMON_BLACEPHALON_NORMAL")]
    ExtendedV0806PokemonBlacephalonNormal,
    #[serde(rename = "EXTENDED_V0807_POKEMON_ZERAORA")]
    ExtendedV0807PokemonZeraora,
    #[serde(rename = "EXTENDED_V0807_POKEMON_ZERAORA_NORMAL")]
    ExtendedV0807PokemonZeraoraNormal,
    #[serde(rename = "EXTENDED_V0808_POKEMON_MELTAN")]
    ExtendedV0808PokemonMeltan,
    #[serde(rename = "EXTENDED_V0808_POKEMON_MELTAN_NORMAL")]
    ExtendedV0808PokemonMeltanNormal,
    #[serde(rename = "EXTENDED_V0809_POKEMON_MELMETAL")]
    ExtendedV0809PokemonMelmetal,
    #[serde(rename = "EXTENDED_V0809_POKEMON_MELMETAL_NORMAL")]
    ExtendedV0809PokemonMelmetalNormal,
    #[serde(rename = "EXTENDED_V0810_POKEMON_GROOKEY")]
    ExtendedV0810PokemonGrookey,
    #[serde(rename = "EXTENDED_V0810_POKEMON_GROOKEY_NORMAL")]
    ExtendedV0810PokemonGrookeyNormal,
    #[serde(rename = "EXTENDED_V0811_POKEMON_THWACKEY")]
    ExtendedV0811PokemonThwackey,
    #[serde(rename = "EXTENDED_V0811_POKEMON_THWACKEY_NORMAL")]
    ExtendedV0811PokemonThwackeyNormal,
    #[serde(rename = "EXTENDED_V0812_POKEMON_RILLABOOM")]
    ExtendedV0812PokemonRillaboom,
    #[serde(rename = "EXTENDED_V0812_POKEMON_RILLABOOM_NORMAL")]
    ExtendedV0812PokemonRillaboomNormal,
    #[serde(rename = "EXTENDED_V0813_POKEMON_SCORBUNNY")]
    ExtendedV0813PokemonScorbunny,
    #[serde(rename = "EXTENDED_V0813_POKEMON_SCORBUNNY_NORMAL")]
    ExtendedV0813PokemonScorbunnyNormal,
    #[serde(rename = "EXTENDED_V0814_POKEMON_RABOOT")]
    ExtendedV0814PokemonRaboot,
    #[serde(rename = "EXTENDED_V0814_POKEMON_RABOOT_NORMAL")]
    ExtendedV0814PokemonRabootNormal,
    #[serde(rename = "EXTENDED_V0815_POKEMON_CINDERACE")]
    ExtendedV0815PokemonCinderace,
    #[serde(rename = "EXTENDED_V0815_POKEMON_CINDERACE_NORMAL")]
    ExtendedV0815PokemonCinderaceNormal,
    #[serde(rename = "EXTENDED_V0816_POKEMON_SOBBLE")]
    ExtendedV0816PokemonSobble,
    #[serde(rename = "EXTENDED_V0816_POKEMON_SOBBLE_NORMAL")]
    ExtendedV0816PokemonSobbleNormal,
    #[serde(rename = "EXTENDED_V0817_POKEMON_DRIZZILE")]
    ExtendedV0817PokemonDrizzile,
    #[serde(rename = "EXTENDED_V0817_POKEMON_DRIZZILE_NORMAL")]
    ExtendedV0817PokemonDrizzileNormal,
    #[serde(rename = "EXTENDED_V0818_POKEMON_INTELEON")]
    ExtendedV0818PokemonInteleon,
    #[serde(rename = "EXTENDED_V0818_POKEMON_INTELEON_NORMAL")]
    ExtendedV0818PokemonInteleonNormal,
    #[serde(rename = "EXTENDED_V0819_POKEMON_SKWOVET")]
    ExtendedV0819PokemonSkwovet,
    #[serde(rename = "EXTENDED_V0819_POKEMON_SKWOVET_NORMAL")]
    ExtendedV0819PokemonSkwovetNormal,
    #[serde(rename = "EXTENDED_V0820_POKEMON_GREEDENT")]
    ExtendedV0820PokemonGreedent,
    #[serde(rename = "EXTENDED_V0820_POKEMON_GREEDENT_NORMAL")]
    ExtendedV0820PokemonGreedentNormal,
    #[serde(rename = "EXTENDED_V0821_POKEMON_ROOKIDEE")]
    ExtendedV0821PokemonRookidee,
    #[serde(rename = "EXTENDED_V0821_POKEMON_ROOKIDEE_NORMAL")]
    ExtendedV0821PokemonRookideeNormal,
    #[serde(rename = "EXTENDED_V0822_POKEMON_CORVISQUIRE")]
    ExtendedV0822PokemonCorvisquire,
    #[serde(rename = "EXTENDED_V0822_POKEMON_CORVISQUIRE_NORMAL")]
    ExtendedV0822PokemonCorvisquireNormal,
    #[serde(rename = "EXTENDED_V0823_POKEMON_CORVIKNIGHT")]
    ExtendedV0823PokemonCorviknight,
    #[serde(rename = "EXTENDED_V0823_POKEMON_CORVIKNIGHT_NORMAL")]
    ExtendedV0823PokemonCorviknightNormal,
    #[serde(rename = "EXTENDED_V0824_POKEMON_BLIPBUG")]
    ExtendedV0824PokemonBlipbug,
    #[serde(rename = "EXTENDED_V0824_POKEMON_BLIPBUG_NORMAL")]
    ExtendedV0824PokemonBlipbugNormal,
    #[serde(rename = "EXTENDED_V0825_POKEMON_DOTTLER")]
    ExtendedV0825PokemonDottler,
    #[serde(rename = "EXTENDED_V0825_POKEMON_DOTTLER_NORMAL")]
    ExtendedV0825PokemonDottlerNormal,
    #[serde(rename = "EXTENDED_V0826_POKEMON_ORBEETLE")]
    ExtendedV0826PokemonOrbeetle,
    #[serde(rename = "EXTENDED_V0826_POKEMON_ORBEETLE_NORMAL")]
    ExtendedV0826PokemonOrbeetleNormal,
    #[serde(rename = "EXTENDED_V0827_POKEMON_NICKIT")]
    ExtendedV0827PokemonNickit,
    #[serde(rename = "EXTENDED_V0827_POKEMON_NICKIT_NORMAL")]
    ExtendedV0827PokemonNickitNormal,
    #[serde(rename = "EXTENDED_V0828_POKEMON_THIEVUL")]
    ExtendedV0828PokemonThievul,
    #[serde(rename = "EXTENDED_V0828_POKEMON_THIEVUL_NORMAL")]
    ExtendedV0828PokemonThievulNormal,
    #[serde(rename = "EXTENDED_V0829_POKEMON_GOSSIFLEUR")]
    ExtendedV0829PokemonGossifleur,
    #[serde(rename = "EXTENDED_V0829_POKEMON_GOSSIFLEUR_NORMAL")]
    ExtendedV0829PokemonGossifleurNormal,
    #[serde(rename = "EXTENDED_V0830_POKEMON_ELDEGOSS")]
    ExtendedV0830PokemonEldegoss,
    #[serde(rename = "EXTENDED_V0830_POKEMON_ELDEGOSS_NORMAL")]
    ExtendedV0830PokemonEldegossNormal,
    #[serde(rename = "EXTENDED_V0831_POKEMON_WOOLOO")]
    ExtendedV0831PokemonWooloo,
    #[serde(rename = "EXTENDED_V0831_POKEMON_WOOLOO_NORMAL")]
    ExtendedV0831PokemonWoolooNormal,
    #[serde(rename = "EXTENDED_V0832_POKEMON_DUBWOOL")]
    ExtendedV0832PokemonDubwool,
    #[serde(rename = "EXTENDED_V0832_POKEMON_DUBWOOL_NORMAL")]
    ExtendedV0832PokemonDubwoolNormal,
    #[serde(rename = "EXTENDED_V0833_POKEMON_CHEWTLE")]
    ExtendedV0833PokemonChewtle,
    #[serde(rename = "EXTENDED_V0833_POKEMON_CHEWTLE_NORMAL")]
    ExtendedV0833PokemonChewtleNormal,
    #[serde(rename = "EXTENDED_V0834_POKEMON_DREDNAW")]
    ExtendedV0834PokemonDrednaw,
    #[serde(rename = "EXTENDED_V0834_POKEMON_DREDNAW_NORMAL")]
    ExtendedV0834PokemonDrednawNormal,
    #[serde(rename = "EXTENDED_V0835_POKEMON_YAMPER")]
    ExtendedV0835PokemonYamper,
    #[serde(rename = "EXTENDED_V0835_POKEMON_YAMPER_NORMAL")]
    ExtendedV0835PokemonYamperNormal,
    #[serde(rename = "EXTENDED_V0836_POKEMON_BOLTUND")]
    ExtendedV0836PokemonBoltund,
    #[serde(rename = "EXTENDED_V0836_POKEMON_BOLTUND_NORMAL")]
    ExtendedV0836PokemonBoltundNormal,
    #[serde(rename = "EXTENDED_V0837_POKEMON_ROLYCOLY")]
    ExtendedV0837PokemonRolycoly,
    #[serde(rename = "EXTENDED_V0837_POKEMON_ROLYCOLY_NORMAL")]
    ExtendedV0837PokemonRolycolyNormal,
    #[serde(rename = "EXTENDED_V0838_POKEMON_CARKOL")]
    ExtendedV0838PokemonCarkol,
    #[serde(rename = "EXTENDED_V0838_POKEMON_CARKOL_NORMAL")]
    ExtendedV0838PokemonCarkolNormal,
    #[serde(rename = "EXTENDED_V0839_POKEMON_COALOSSAL")]
    ExtendedV0839PokemonCoalossal,
    #[serde(rename = "EXTENDED_V0839_POKEMON_COALOSSAL_NORMAL")]
    ExtendedV0839PokemonCoalossalNormal,
    #[serde(rename = "EXTENDED_V0840_POKEMON_APPLIN")]
    ExtendedV0840PokemonApplin,
    #[serde(rename = "EXTENDED_V0840_POKEMON_APPLIN_NORMAL")]
    ExtendedV0840PokemonApplinNormal,
    #[serde(rename = "EXTENDED_V0841_POKEMON_FLAPPLE")]
    ExtendedV0841PokemonFlapple,
    #[serde(rename = "EXTENDED_V0841_POKEMON_FLAPPLE_NORMAL")]
    ExtendedV0841PokemonFlappleNormal,
    #[serde(rename = "EXTENDED_V0842_POKEMON_APPLETUN")]
    ExtendedV0842PokemonAppletun,
    #[serde(rename = "EXTENDED_V0842_POKEMON_APPLETUN_NORMAL")]
    ExtendedV0842PokemonAppletunNormal,
    #[serde(rename = "EXTENDED_V0843_POKEMON_SILICOBRA")]
    ExtendedV0843PokemonSilicobra,
    #[serde(rename = "EXTENDED_V0843_POKEMON_SILICOBRA_NORMAL")]
    ExtendedV0843PokemonSilicobraNormal,
    #[serde(rename = "EXTENDED_V0844_POKEMON_SANDACONDA")]
    ExtendedV0844PokemonSandaconda,
    #[serde(rename = "EXTENDED_V0844_POKEMON_SANDACONDA_NORMAL")]
    ExtendedV0844PokemonSandacondaNormal,
    #[serde(rename = "EXTENDED_V0845_POKEMON_CRAMORANT")]
    ExtendedV0845PokemonCramorant,
    #[serde(rename = "EXTENDED_V0845_POKEMON_CRAMORANT_GORGING")]
    ExtendedV0845PokemonCramorantGorging,
    #[serde(rename = "EXTENDED_V0845_POKEMON_CRAMORANT_GULPING")]
    ExtendedV0845PokemonCramorantGulping,
    #[serde(rename = "EXTENDED_V0845_POKEMON_CRAMORANT_NORMAL")]
    ExtendedV0845PokemonCramorantNormal,
    #[serde(rename = "EXTENDED_V0846_POKEMON_ARROKUDA")]
    ExtendedV0846PokemonArrokuda,
    #[serde(rename = "EXTENDED_V0846_POKEMON_ARROKUDA_NORMAL")]
    ExtendedV0846PokemonArrokudaNormal,
    #[serde(rename = "EXTENDED_V0847_POKEMON_BARRASKEWDA")]
    ExtendedV0847PokemonBarraskewda,
    #[serde(rename = "EXTENDED_V0847_POKEMON_BARRASKEWDA_NORMAL")]
    ExtendedV0847PokemonBarraskewdaNormal,
    #[serde(rename = "EXTENDED_V0848_POKEMON_TOXEL")]
    ExtendedV0848PokemonToxel,
    #[serde(rename = "EXTENDED_V0848_POKEMON_TOXEL_NORMAL")]
    ExtendedV0848PokemonToxelNormal,
    #[serde(rename = "EXTENDED_V0849_POKEMON_TOXTRICITY")]
    ExtendedV0849PokemonToxtricity,
    #[serde(rename = "EXTENDED_V0849_POKEMON_TOXTRICITY_AMPED")]
    ExtendedV0849PokemonToxtricityAmped,
    #[serde(rename = "EXTENDED_V0849_POKEMON_TOXTRICITY_LOW_KEY")]
    ExtendedV0849PokemonToxtricityLowKey,
    #[serde(rename = "EXTENDED_V0850_POKEMON_SIZZLIPEDE")]
    ExtendedV0850PokemonSizzlipede,
    #[serde(rename = "EXTENDED_V0850_POKEMON_SIZZLIPEDE_NORMAL")]
    ExtendedV0850PokemonSizzlipedeNormal,
    #[serde(rename = "EXTENDED_V0851_POKEMON_CENTISKORCH")]
    ExtendedV0851PokemonCentiskorch,
    #[serde(rename = "EXTENDED_V0851_POKEMON_CENTISKORCH_NORMAL")]
    ExtendedV0851PokemonCentiskorchNormal,
    #[serde(rename = "EXTENDED_V0852_POKEMON_CLOBBOPUS")]
    ExtendedV0852PokemonClobbopus,
    #[serde(rename = "EXTENDED_V0852_POKEMON_CLOBBOPUS_NORMAL")]
    ExtendedV0852PokemonClobbopusNormal,
    #[serde(rename = "EXTENDED_V0853_POKEMON_GRAPPLOCT")]
    ExtendedV0853PokemonGrapploct,
    #[serde(rename = "EXTENDED_V0853_POKEMON_GRAPPLOCT_NORMAL")]
    ExtendedV0853PokemonGrapploctNormal,
    #[serde(rename = "EXTENDED_V0854_POKEMON_SINISTEA")]
    ExtendedV0854PokemonSinistea,
    #[serde(rename = "EXTENDED_V0854_POKEMON_SINISTEA_A_HALLOWEEN_2026_01")]
    ExtendedV0854PokemonSinisteaAHalloween202601,
    #[serde(rename = "EXTENDED_V0854_POKEMON_SINISTEA_ANTIQUE")]
    ExtendedV0854PokemonSinisteaAntique,
    #[serde(rename = "EXTENDED_V0854_POKEMON_SINISTEA_P_HALLOWEEN_2026_01")]
    ExtendedV0854PokemonSinisteaPHalloween202601,
    #[serde(rename = "EXTENDED_V0854_POKEMON_SINISTEA_PHONY")]
    ExtendedV0854PokemonSinisteaPhony,
    #[serde(rename = "EXTENDED_V0855_POKEMON_POLTEAGEIST")]
    ExtendedV0855PokemonPolteageist,
    #[serde(rename = "EXTENDED_V0855_POKEMON_POLTEAGEIST_A_HALLOWEEN_2026_01")]
    ExtendedV0855PokemonPolteageistAHalloween202601,
    #[serde(rename = "EXTENDED_V0855_POKEMON_POLTEAGEIST_ANTIQUE")]
    ExtendedV0855PokemonPolteageistAntique,
    #[serde(rename = "EXTENDED_V0855_POKEMON_POLTEAGEIST_P_HALLOWEEN_2026_01")]
    ExtendedV0855PokemonPolteageistPHalloween202601,
    #[serde(rename = "EXTENDED_V0855_POKEMON_POLTEAGEIST_PHONY")]
    ExtendedV0855PokemonPolteageistPhony,
    #[serde(rename = "EXTENDED_V0856_POKEMON_HATENNA")]
    ExtendedV0856PokemonHatenna,
    #[serde(rename = "EXTENDED_V0856_POKEMON_HATENNA_NORMAL")]
    ExtendedV0856PokemonHatennaNormal,
    #[serde(rename = "EXTENDED_V0857_POKEMON_HATTREM")]
    ExtendedV0857PokemonHattrem,
    #[serde(rename = "EXTENDED_V0857_POKEMON_HATTREM_NORMAL")]
    ExtendedV0857PokemonHattremNormal,
    #[serde(rename = "EXTENDED_V0858_POKEMON_HATTERENE")]
    ExtendedV0858PokemonHatterene,
    #[serde(rename = "EXTENDED_V0858_POKEMON_HATTERENE_NORMAL")]
    ExtendedV0858PokemonHattereneNormal,
    #[serde(rename = "EXTENDED_V0859_POKEMON_IMPIDIMP")]
    ExtendedV0859PokemonImpidimp,
    #[serde(rename = "EXTENDED_V0859_POKEMON_IMPIDIMP_NORMAL")]
    ExtendedV0859PokemonImpidimpNormal,
    #[serde(rename = "EXTENDED_V0860_POKEMON_MORGREM")]
    ExtendedV0860PokemonMorgrem,
    #[serde(rename = "EXTENDED_V0860_POKEMON_MORGREM_NORMAL")]
    ExtendedV0860PokemonMorgremNormal,
    #[serde(rename = "EXTENDED_V0861_POKEMON_GRIMMSNARL")]
    ExtendedV0861PokemonGrimmsnarl,
    #[serde(rename = "EXTENDED_V0861_POKEMON_GRIMMSNARL_NORMAL")]
    ExtendedV0861PokemonGrimmsnarlNormal,
    #[serde(rename = "EXTENDED_V0862_POKEMON_OBSTAGOON")]
    ExtendedV0862PokemonObstagoon,
    #[serde(rename = "EXTENDED_V0862_POKEMON_OBSTAGOON_NORMAL")]
    ExtendedV0862PokemonObstagoonNormal,
    #[serde(rename = "EXTENDED_V0863_POKEMON_PERRSERKER")]
    ExtendedV0863PokemonPerrserker,
    #[serde(rename = "EXTENDED_V0863_POKEMON_PERRSERKER_NORMAL")]
    ExtendedV0863PokemonPerrserkerNormal,
    #[serde(rename = "EXTENDED_V0864_POKEMON_CURSOLA")]
    ExtendedV0864PokemonCursola,
    #[serde(rename = "EXTENDED_V0864_POKEMON_CURSOLA_NORMAL")]
    ExtendedV0864PokemonCursolaNormal,
    #[serde(rename = "EXTENDED_V0865_POKEMON_SIRFETCHD")]
    ExtendedV0865PokemonSirfetchd,
    #[serde(rename = "EXTENDED_V0865_POKEMON_SIRFETCHD_NORMAL")]
    ExtendedV0865PokemonSirfetchdNormal,
    #[serde(rename = "EXTENDED_V0866_POKEMON_MR_RIME")]
    ExtendedV0866PokemonMrRime,
    #[serde(rename = "EXTENDED_V0866_POKEMON_MR_RIME_NORMAL")]
    ExtendedV0866PokemonMrRimeNormal,
    #[serde(rename = "EXTENDED_V0867_POKEMON_RUNERIGUS")]
    ExtendedV0867PokemonRunerigus,
    #[serde(rename = "EXTENDED_V0867_POKEMON_RUNERIGUS_NORMAL")]
    ExtendedV0867PokemonRunerigusNormal,
    #[serde(rename = "EXTENDED_V0868_POKEMON_MILCERY")]
    ExtendedV0868PokemonMilcery,
    #[serde(rename = "EXTENDED_V0868_POKEMON_MILCERY_NORMAL")]
    ExtendedV0868PokemonMilceryNormal,
    #[serde(rename = "EXTENDED_V0869_POKEMON_ALCREMIE")]
    ExtendedV0869PokemonAlcremie,
    #[serde(rename = "EXTENDED_V0869_POKEMON_ALCREMIE_NORMAL")]
    ExtendedV0869PokemonAlcremieNormal,
    #[serde(rename = "EXTENDED_V0870_POKEMON_FALINKS")]
    ExtendedV0870PokemonFalinks,
    #[serde(rename = "EXTENDED_V0870_POKEMON_FALINKS_GOFEST_2025_TRAIN_CONDUCTOR")]
    ExtendedV0870PokemonFalinksGofest2025TrainConductor,
    #[serde(rename = "EXTENDED_V0870_POKEMON_FALINKS_NORMAL")]
    ExtendedV0870PokemonFalinksNormal,
    #[serde(rename = "EXTENDED_V0871_POKEMON_PINCURCHIN")]
    ExtendedV0871PokemonPincurchin,
    #[serde(rename = "EXTENDED_V0871_POKEMON_PINCURCHIN_NORMAL")]
    ExtendedV0871PokemonPincurchinNormal,
    #[serde(rename = "EXTENDED_V0872_POKEMON_SNOM")]
    ExtendedV0872PokemonSnom,
    #[serde(rename = "EXTENDED_V0872_POKEMON_SNOM_NORMAL")]
    ExtendedV0872PokemonSnomNormal,
    #[serde(rename = "EXTENDED_V0873_POKEMON_FROSMOTH")]
    ExtendedV0873PokemonFrosmoth,
    #[serde(rename = "EXTENDED_V0873_POKEMON_FROSMOTH_NORMAL")]
    ExtendedV0873PokemonFrosmothNormal,
    #[serde(rename = "EXTENDED_V0874_POKEMON_STONJOURNER")]
    ExtendedV0874PokemonStonjourner,
    #[serde(rename = "EXTENDED_V0874_POKEMON_STONJOURNER_NORMAL")]
    ExtendedV0874PokemonStonjournerNormal,
    #[serde(rename = "EXTENDED_V0875_POKEMON_EISCUE")]
    ExtendedV0875PokemonEiscue,
    #[serde(rename = "EXTENDED_V0875_POKEMON_EISCUE_ICE")]
    ExtendedV0875PokemonEiscueIce,
    #[serde(rename = "EXTENDED_V0875_POKEMON_EISCUE_NOICE")]
    ExtendedV0875PokemonEiscueNoice,
    #[serde(rename = "EXTENDED_V0876_POKEMON_INDEEDEE")]
    ExtendedV0876PokemonIndeedee,
    #[serde(rename = "EXTENDED_V0876_POKEMON_INDEEDEE_FEMALE")]
    ExtendedV0876PokemonIndeedeeFemale,
    #[serde(rename = "EXTENDED_V0876_POKEMON_INDEEDEE_MALE")]
    ExtendedV0876PokemonIndeedeeMale,
    #[serde(rename = "EXTENDED_V0877_POKEMON_MORPEKO")]
    ExtendedV0877PokemonMorpeko,
    #[serde(rename = "EXTENDED_V0877_POKEMON_MORPEKO_FULL_BELLY")]
    ExtendedV0877PokemonMorpekoFullBelly,
    #[serde(rename = "EXTENDED_V0877_POKEMON_MORPEKO_HANGRY")]
    ExtendedV0877PokemonMorpekoHangry,
    #[serde(rename = "EXTENDED_V0878_POKEMON_CUFANT")]
    ExtendedV0878PokemonCufant,
    #[serde(rename = "EXTENDED_V0878_POKEMON_CUFANT_NORMAL")]
    ExtendedV0878PokemonCufantNormal,
    #[serde(rename = "EXTENDED_V0879_POKEMON_COPPERAJAH")]
    ExtendedV0879PokemonCopperajah,
    #[serde(rename = "EXTENDED_V0879_POKEMON_COPPERAJAH_NORMAL")]
    ExtendedV0879PokemonCopperajahNormal,
    #[serde(rename = "EXTENDED_V0880_POKEMON_DRACOZOLT")]
    ExtendedV0880PokemonDracozolt,
    #[serde(rename = "EXTENDED_V0880_POKEMON_DRACOZOLT_NORMAL")]
    ExtendedV0880PokemonDracozoltNormal,
    #[serde(rename = "EXTENDED_V0881_POKEMON_ARCTOZOLT")]
    ExtendedV0881PokemonArctozolt,
    #[serde(rename = "EXTENDED_V0881_POKEMON_ARCTOZOLT_NORMAL")]
    ExtendedV0881PokemonArctozoltNormal,
    #[serde(rename = "EXTENDED_V0882_POKEMON_DRACOVISH")]
    ExtendedV0882PokemonDracovish,
    #[serde(rename = "EXTENDED_V0882_POKEMON_DRACOVISH_NORMAL")]
    ExtendedV0882PokemonDracovishNormal,
    #[serde(rename = "EXTENDED_V0883_POKEMON_ARCTOVISH")]
    ExtendedV0883PokemonArctovish,
    #[serde(rename = "EXTENDED_V0883_POKEMON_ARCTOVISH_NORMAL")]
    ExtendedV0883PokemonArctovishNormal,
    #[serde(rename = "EXTENDED_V0884_POKEMON_DURALUDON")]
    ExtendedV0884PokemonDuraludon,
    #[serde(rename = "EXTENDED_V0884_POKEMON_DURALUDON_NORMAL")]
    ExtendedV0884PokemonDuraludonNormal,
    #[serde(rename = "EXTENDED_V0885_POKEMON_DREEPY")]
    ExtendedV0885PokemonDreepy,
    #[serde(rename = "EXTENDED_V0885_POKEMON_DREEPY_NORMAL")]
    ExtendedV0885PokemonDreepyNormal,
    #[serde(rename = "EXTENDED_V0886_POKEMON_DRAKLOAK")]
    ExtendedV0886PokemonDrakloak,
    #[serde(rename = "EXTENDED_V0886_POKEMON_DRAKLOAK_NORMAL")]
    ExtendedV0886PokemonDrakloakNormal,
    #[serde(rename = "EXTENDED_V0887_POKEMON_DRAGAPULT")]
    ExtendedV0887PokemonDragapult,
    #[serde(rename = "EXTENDED_V0887_POKEMON_DRAGAPULT_NORMAL")]
    ExtendedV0887PokemonDragapultNormal,
    #[serde(rename = "EXTENDED_V0888_POKEMON_ZACIAN")]
    ExtendedV0888PokemonZacian,
    #[serde(rename = "EXTENDED_V0888_POKEMON_ZACIAN_CROWNED_SWORD")]
    ExtendedV0888PokemonZacianCrownedSword,
    #[serde(rename = "EXTENDED_V0888_POKEMON_ZACIAN_HERO")]
    ExtendedV0888PokemonZacianHero,
    #[serde(rename = "EXTENDED_V0889_POKEMON_ZAMAZENTA")]
    ExtendedV0889PokemonZamazenta,
    #[serde(rename = "EXTENDED_V0889_POKEMON_ZAMAZENTA_CROWNED_SHIELD")]
    ExtendedV0889PokemonZamazentaCrownedShield,
    #[serde(rename = "EXTENDED_V0889_POKEMON_ZAMAZENTA_HERO")]
    ExtendedV0889PokemonZamazentaHero,
    #[serde(rename = "EXTENDED_V0890_POKEMON_ETERNATUS")]
    ExtendedV0890PokemonEternatus,
    #[serde(rename = "EXTENDED_V0890_POKEMON_ETERNATUS_ETERNAMAX")]
    ExtendedV0890PokemonEternatusEternamax,
    #[serde(rename = "EXTENDED_V0890_POKEMON_ETERNATUS_NORMAL")]
    ExtendedV0890PokemonEternatusNormal,
    #[serde(rename = "EXTENDED_V0891_POKEMON_KUBFU")]
    ExtendedV0891PokemonKubfu,
    #[serde(rename = "EXTENDED_V0891_POKEMON_KUBFU_NORMAL")]
    ExtendedV0891PokemonKubfuNormal,
    #[serde(rename = "EXTENDED_V0892_POKEMON_URSHIFU")]
    ExtendedV0892PokemonUrshifu,
    #[serde(rename = "EXTENDED_V0892_POKEMON_URSHIFU_RAPID_STRIKE")]
    ExtendedV0892PokemonUrshifuRapidStrike,
    #[serde(rename = "EXTENDED_V0892_POKEMON_URSHIFU_SINGLE_STRIKE")]
    ExtendedV0892PokemonUrshifuSingleStrike,
    #[serde(rename = "EXTENDED_V0893_POKEMON_ZARUDE")]
    ExtendedV0893PokemonZarude,
    #[serde(rename = "EXTENDED_V0893_POKEMON_ZARUDE_NORMAL")]
    ExtendedV0893PokemonZarudeNormal,
    #[serde(rename = "EXTENDED_V0894_POKEMON_REGIELEKI")]
    ExtendedV0894PokemonRegieleki,
    #[serde(rename = "EXTENDED_V0894_POKEMON_REGIELEKI_NORMAL")]
    ExtendedV0894PokemonRegielekiNormal,
    #[serde(rename = "EXTENDED_V0895_POKEMON_REGIDRAGO")]
    ExtendedV0895PokemonRegidrago,
    #[serde(rename = "EXTENDED_V0895_POKEMON_REGIDRAGO_NORMAL")]
    ExtendedV0895PokemonRegidragoNormal,
    #[serde(rename = "EXTENDED_V0896_POKEMON_GLASTRIER")]
    ExtendedV0896PokemonGlastrier,
    #[serde(rename = "EXTENDED_V0896_POKEMON_GLASTRIER_NORMAL")]
    ExtendedV0896PokemonGlastrierNormal,
    #[serde(rename = "EXTENDED_V0897_POKEMON_SPECTRIER")]
    ExtendedV0897PokemonSpectrier,
    #[serde(rename = "EXTENDED_V0897_POKEMON_SPECTRIER_NORMAL")]
    ExtendedV0897PokemonSpectrierNormal,
    #[serde(rename = "EXTENDED_V0898_POKEMON_CALYREX")]
    ExtendedV0898PokemonCalyrex,
    #[serde(rename = "EXTENDED_V0898_POKEMON_CALYREX_ICE_RIDER")]
    ExtendedV0898PokemonCalyrexIceRider,
    #[serde(rename = "EXTENDED_V0898_POKEMON_CALYREX_NORMAL")]
    ExtendedV0898PokemonCalyrexNormal,
    #[serde(rename = "EXTENDED_V0898_POKEMON_CALYREX_SHADOW_RIDER")]
    ExtendedV0898PokemonCalyrexShadowRider,
    #[serde(rename = "EXTENDED_V0899_POKEMON_WYRDEER")]
    ExtendedV0899PokemonWyrdeer,
    #[serde(rename = "EXTENDED_V0899_POKEMON_WYRDEER_NORMAL")]
    ExtendedV0899PokemonWyrdeerNormal,
    #[serde(rename = "EXTENDED_V0900_POKEMON_KLEAVOR")]
    ExtendedV0900PokemonKleavor,
    #[serde(rename = "EXTENDED_V0900_POKEMON_KLEAVOR_NORMAL")]
    ExtendedV0900PokemonKleavorNormal,
    #[serde(rename = "EXTENDED_V0901_POKEMON_URSALUNA")]
    ExtendedV0901PokemonUrsaluna,
    #[serde(rename = "EXTENDED_V0901_POKEMON_URSALUNA_NORMAL")]
    ExtendedV0901PokemonUrsalunaNormal,
    #[serde(rename = "EXTENDED_V0902_POKEMON_BASCULEGION")]
    ExtendedV0902PokemonBasculegion,
    #[serde(rename = "EXTENDED_V0902_POKEMON_BASCULEGION_FEMALE")]
    ExtendedV0902PokemonBasculegionFemale,
    #[serde(rename = "EXTENDED_V0902_POKEMON_BASCULEGION_NORMAL")]
    ExtendedV0902PokemonBasculegionNormal,
    #[serde(rename = "EXTENDED_V0903_POKEMON_SNEASLER")]
    ExtendedV0903PokemonSneasler,
    #[serde(rename = "EXTENDED_V0903_POKEMON_SNEASLER_NORMAL")]
    ExtendedV0903PokemonSneaslerNormal,
    #[serde(rename = "EXTENDED_V0904_POKEMON_OVERQWIL")]
    ExtendedV0904PokemonOverqwil,
    #[serde(rename = "EXTENDED_V0904_POKEMON_OVERQWIL_NORMAL")]
    ExtendedV0904PokemonOverqwilNormal,
    #[serde(rename = "EXTENDED_V0905_POKEMON_ENAMORUS")]
    ExtendedV0905PokemonEnamorus,
    #[serde(rename = "EXTENDED_V0905_POKEMON_ENAMORUS_INCARNATE")]
    ExtendedV0905PokemonEnamorusIncarnate,
    #[serde(rename = "EXTENDED_V0905_POKEMON_ENAMORUS_THERIAN")]
    ExtendedV0905PokemonEnamorusTherian,
    #[serde(rename = "EXTENDED_V0906_POKEMON_SPRIGATITO")]
    ExtendedV0906PokemonSprigatito,
    #[serde(rename = "EXTENDED_V0906_POKEMON_SPRIGATITO_NORMAL")]
    ExtendedV0906PokemonSprigatitoNormal,
    #[serde(rename = "EXTENDED_V0907_POKEMON_FLORAGATO")]
    ExtendedV0907PokemonFloragato,
    #[serde(rename = "EXTENDED_V0907_POKEMON_FLORAGATO_NORMAL")]
    ExtendedV0907PokemonFloragatoNormal,
    #[serde(rename = "EXTENDED_V0908_POKEMON_MEOWSCARADA")]
    ExtendedV0908PokemonMeowscarada,
    #[serde(rename = "EXTENDED_V0908_POKEMON_MEOWSCARADA_NORMAL")]
    ExtendedV0908PokemonMeowscaradaNormal,
    #[serde(rename = "EXTENDED_V0909_POKEMON_FUECOCO")]
    ExtendedV0909PokemonFuecoco,
    #[serde(rename = "EXTENDED_V0909_POKEMON_FUECOCO_NORMAL")]
    ExtendedV0909PokemonFuecocoNormal,
    #[serde(rename = "EXTENDED_V0910_POKEMON_CROCALOR")]
    ExtendedV0910PokemonCrocalor,
    #[serde(rename = "EXTENDED_V0910_POKEMON_CROCALOR_NORMAL")]
    ExtendedV0910PokemonCrocalorNormal,
    #[serde(rename = "EXTENDED_V0911_POKEMON_SKELEDIRGE")]
    ExtendedV0911PokemonSkeledirge,
    #[serde(rename = "EXTENDED_V0911_POKEMON_SKELEDIRGE_NORMAL")]
    ExtendedV0911PokemonSkeledirgeNormal,
    #[serde(rename = "EXTENDED_V0912_POKEMON_QUAXLY")]
    ExtendedV0912PokemonQuaxly,
    #[serde(rename = "EXTENDED_V0912_POKEMON_QUAXLY_NORMAL")]
    ExtendedV0912PokemonQuaxlyNormal,
    #[serde(rename = "EXTENDED_V0913_POKEMON_QUAXWELL")]
    ExtendedV0913PokemonQuaxwell,
    #[serde(rename = "EXTENDED_V0913_POKEMON_QUAXWELL_NORMAL")]
    ExtendedV0913PokemonQuaxwellNormal,
    #[serde(rename = "EXTENDED_V0914_POKEMON_QUAQUAVAL")]
    ExtendedV0914PokemonQuaquaval,
    #[serde(rename = "EXTENDED_V0914_POKEMON_QUAQUAVAL_NORMAL")]
    ExtendedV0914PokemonQuaquavalNormal,
    #[serde(rename = "EXTENDED_V0915_POKEMON_LECHONK")]
    ExtendedV0915PokemonLechonk,
    #[serde(rename = "EXTENDED_V0915_POKEMON_LECHONK_NORMAL")]
    ExtendedV0915PokemonLechonkNormal,
    #[serde(rename = "EXTENDED_V0916_POKEMON_OINKOLOGNE")]
    ExtendedV0916PokemonOinkologne,
    #[serde(rename = "EXTENDED_V0916_POKEMON_OINKOLOGNE_FEMALE")]
    ExtendedV0916PokemonOinkologneFemale,
    #[serde(rename = "EXTENDED_V0916_POKEMON_OINKOLOGNE_NORMAL")]
    ExtendedV0916PokemonOinkologneNormal,
    #[serde(rename = "EXTENDED_V0917_POKEMON_TAROUNTULA")]
    ExtendedV0917PokemonTarountula,
    #[serde(rename = "EXTENDED_V0917_POKEMON_TAROUNTULA_NORMAL")]
    ExtendedV0917PokemonTarountulaNormal,
    #[serde(rename = "EXTENDED_V0918_POKEMON_SPIDOPS")]
    ExtendedV0918PokemonSpidops,
    #[serde(rename = "EXTENDED_V0918_POKEMON_SPIDOPS_NORMAL")]
    ExtendedV0918PokemonSpidopsNormal,
    #[serde(rename = "EXTENDED_V0919_POKEMON_NYMBLE")]
    ExtendedV0919PokemonNymble,
    #[serde(rename = "EXTENDED_V0919_POKEMON_NYMBLE_NORMAL")]
    ExtendedV0919PokemonNymbleNormal,
    #[serde(rename = "EXTENDED_V0920_POKEMON_LOKIX")]
    ExtendedV0920PokemonLokix,
    #[serde(rename = "EXTENDED_V0920_POKEMON_LOKIX_NORMAL")]
    ExtendedV0920PokemonLokixNormal,
    #[serde(rename = "EXTENDED_V0921_POKEMON_PAWMI")]
    ExtendedV0921PokemonPawmi,
    #[serde(rename = "EXTENDED_V0921_POKEMON_PAWMI_NORMAL")]
    ExtendedV0921PokemonPawmiNormal,
    #[serde(rename = "EXTENDED_V0922_POKEMON_PAWMO")]
    ExtendedV0922PokemonPawmo,
    #[serde(rename = "EXTENDED_V0922_POKEMON_PAWMO_NORMAL")]
    ExtendedV0922PokemonPawmoNormal,
    #[serde(rename = "EXTENDED_V0923_POKEMON_PAWMOT")]
    ExtendedV0923PokemonPawmot,
    #[serde(rename = "EXTENDED_V0923_POKEMON_PAWMOT_NORMAL")]
    ExtendedV0923PokemonPawmotNormal,
    #[serde(rename = "EXTENDED_V0924_POKEMON_TANDEMAUS")]
    ExtendedV0924PokemonTandemaus,
    #[serde(rename = "EXTENDED_V0924_POKEMON_TANDEMAUS_NORMAL")]
    ExtendedV0924PokemonTandemausNormal,
    #[serde(rename = "EXTENDED_V0925_POKEMON_MAUSHOLD")]
    ExtendedV0925PokemonMaushold,
    #[serde(rename = "EXTENDED_V0925_POKEMON_MAUSHOLD_FAMILY_OF_FOUR")]
    ExtendedV0925PokemonMausholdFamilyOfFour,
    #[serde(rename = "EXTENDED_V0925_POKEMON_MAUSHOLD_FAMILY_OF_THREE")]
    ExtendedV0925PokemonMausholdFamilyOfThree,
    #[serde(rename = "EXTENDED_V0926_POKEMON_FIDOUGH")]
    ExtendedV0926PokemonFidough,
    #[serde(rename = "EXTENDED_V0926_POKEMON_FIDOUGH_NORMAL")]
    ExtendedV0926PokemonFidoughNormal,
    #[serde(rename = "EXTENDED_V0927_POKEMON_DACHSBUN")]
    ExtendedV0927PokemonDachsbun,
    #[serde(rename = "EXTENDED_V0927_POKEMON_DACHSBUN_NORMAL")]
    ExtendedV0927PokemonDachsbunNormal,
    #[serde(rename = "EXTENDED_V0928_POKEMON_SMOLIV")]
    ExtendedV0928PokemonSmoliv,
    #[serde(rename = "EXTENDED_V0928_POKEMON_SMOLIV_NORMAL")]
    ExtendedV0928PokemonSmolivNormal,
    #[serde(rename = "EXTENDED_V0929_POKEMON_DOLLIV")]
    ExtendedV0929PokemonDolliv,
    #[serde(rename = "EXTENDED_V0929_POKEMON_DOLLIV_NORMAL")]
    ExtendedV0929PokemonDollivNormal,
    #[serde(rename = "EXTENDED_V0930_POKEMON_ARBOLIVA")]
    ExtendedV0930PokemonArboliva,
    #[serde(rename = "EXTENDED_V0930_POKEMON_ARBOLIVA_NORMAL")]
    ExtendedV0930PokemonArbolivaNormal,
    #[serde(rename = "EXTENDED_V0931_POKEMON_SQUAWKABILLY")]
    ExtendedV0931PokemonSquawkabilly,
    #[serde(rename = "EXTENDED_V0931_POKEMON_SQUAWKABILLY_BLUE")]
    ExtendedV0931PokemonSquawkabillyBlue,
    #[serde(rename = "EXTENDED_V0931_POKEMON_SQUAWKABILLY_GREEN")]
    ExtendedV0931PokemonSquawkabillyGreen,
    #[serde(rename = "EXTENDED_V0931_POKEMON_SQUAWKABILLY_WHITE")]
    ExtendedV0931PokemonSquawkabillyWhite,
    #[serde(rename = "EXTENDED_V0931_POKEMON_SQUAWKABILLY_YELLOW")]
    ExtendedV0931PokemonSquawkabillyYellow,
    #[serde(rename = "EXTENDED_V0932_POKEMON_NACLI")]
    ExtendedV0932PokemonNacli,
    #[serde(rename = "EXTENDED_V0932_POKEMON_NACLI_NORMAL")]
    ExtendedV0932PokemonNacliNormal,
    #[serde(rename = "EXTENDED_V0933_POKEMON_NACLSTACK")]
    ExtendedV0933PokemonNaclstack,
    #[serde(rename = "EXTENDED_V0933_POKEMON_NACLSTACK_NORMAL")]
    ExtendedV0933PokemonNaclstackNormal,
    #[serde(rename = "EXTENDED_V0934_POKEMON_GARGANACL")]
    ExtendedV0934PokemonGarganacl,
    #[serde(rename = "EXTENDED_V0934_POKEMON_GARGANACL_NORMAL")]
    ExtendedV0934PokemonGarganaclNormal,
    #[serde(rename = "EXTENDED_V0935_POKEMON_CHARCADET")]
    ExtendedV0935PokemonCharcadet,
    #[serde(rename = "EXTENDED_V0935_POKEMON_CHARCADET_NORMAL")]
    ExtendedV0935PokemonCharcadetNormal,
    #[serde(rename = "EXTENDED_V0936_POKEMON_ARMAROUGE")]
    ExtendedV0936PokemonArmarouge,
    #[serde(rename = "EXTENDED_V0936_POKEMON_ARMAROUGE_NORMAL")]
    ExtendedV0936PokemonArmarougeNormal,
    #[serde(rename = "EXTENDED_V0937_POKEMON_CERULEDGE")]
    ExtendedV0937PokemonCeruledge,
    #[serde(rename = "EXTENDED_V0937_POKEMON_CERULEDGE_NORMAL")]
    ExtendedV0937PokemonCeruledgeNormal,
    #[serde(rename = "EXTENDED_V0938_POKEMON_TADBULB")]
    ExtendedV0938PokemonTadbulb,
    #[serde(rename = "EXTENDED_V0938_POKEMON_TADBULB_NORMAL")]
    ExtendedV0938PokemonTadbulbNormal,
    #[serde(rename = "EXTENDED_V0939_POKEMON_BELLIBOLT")]
    ExtendedV0939PokemonBellibolt,
    #[serde(rename = "EXTENDED_V0939_POKEMON_BELLIBOLT_NORMAL")]
    ExtendedV0939PokemonBelliboltNormal,
    #[serde(rename = "EXTENDED_V0940_POKEMON_WATTREL")]
    ExtendedV0940PokemonWattrel,
    #[serde(rename = "EXTENDED_V0940_POKEMON_WATTREL_NORMAL")]
    ExtendedV0940PokemonWattrelNormal,
    #[serde(rename = "EXTENDED_V0941_POKEMON_KILOWATTREL")]
    ExtendedV0941PokemonKilowattrel,
    #[serde(rename = "EXTENDED_V0941_POKEMON_KILOWATTREL_NORMAL")]
    ExtendedV0941PokemonKilowattrelNormal,
    #[serde(rename = "EXTENDED_V0942_POKEMON_MASCHIFF")]
    ExtendedV0942PokemonMaschiff,
    #[serde(rename = "EXTENDED_V0942_POKEMON_MASCHIFF_NORMAL")]
    ExtendedV0942PokemonMaschiffNormal,
    #[serde(rename = "EXTENDED_V0943_POKEMON_MABOSSTIFF")]
    ExtendedV0943PokemonMabosstiff,
    #[serde(rename = "EXTENDED_V0943_POKEMON_MABOSSTIFF_NORMAL")]
    ExtendedV0943PokemonMabosstiffNormal,
    #[serde(rename = "EXTENDED_V0944_POKEMON_SHROODLE")]
    ExtendedV0944PokemonShroodle,
    #[serde(rename = "EXTENDED_V0944_POKEMON_SHROODLE_NORMAL")]
    ExtendedV0944PokemonShroodleNormal,
    #[serde(rename = "EXTENDED_V0945_POKEMON_GRAFAIAI")]
    ExtendedV0945PokemonGrafaiai,
    #[serde(rename = "EXTENDED_V0945_POKEMON_GRAFAIAI_NORMAL")]
    ExtendedV0945PokemonGrafaiaiNormal,
    #[serde(rename = "EXTENDED_V0946_POKEMON_BRAMBLIN")]
    ExtendedV0946PokemonBramblin,
    #[serde(rename = "EXTENDED_V0946_POKEMON_BRAMBLIN_NORMAL")]
    ExtendedV0946PokemonBramblinNormal,
    #[serde(rename = "EXTENDED_V0947_POKEMON_BRAMBLEGHAST")]
    ExtendedV0947PokemonBrambleghast,
    #[serde(rename = "EXTENDED_V0947_POKEMON_BRAMBLEGHAST_NORMAL")]
    ExtendedV0947PokemonBrambleghastNormal,
    #[serde(rename = "EXTENDED_V0948_POKEMON_TOEDSCOOL")]
    ExtendedV0948PokemonToedscool,
    #[serde(rename = "EXTENDED_V0948_POKEMON_TOEDSCOOL_NORMAL")]
    ExtendedV0948PokemonToedscoolNormal,
    #[serde(rename = "EXTENDED_V0949_POKEMON_TOEDSCRUEL")]
    ExtendedV0949PokemonToedscruel,
    #[serde(rename = "EXTENDED_V0949_POKEMON_TOEDSCRUEL_NORMAL")]
    ExtendedV0949PokemonToedscruelNormal,
    #[serde(rename = "EXTENDED_V0950_POKEMON_KLAWF")]
    ExtendedV0950PokemonKlawf,
    #[serde(rename = "EXTENDED_V0950_POKEMON_KLAWF_NORMAL")]
    ExtendedV0950PokemonKlawfNormal,
    #[serde(rename = "EXTENDED_V0951_POKEMON_CAPSAKID")]
    ExtendedV0951PokemonCapsakid,
    #[serde(rename = "EXTENDED_V0951_POKEMON_CAPSAKID_NORMAL")]
    ExtendedV0951PokemonCapsakidNormal,
    #[serde(rename = "EXTENDED_V0952_POKEMON_SCOVILLAIN")]
    ExtendedV0952PokemonScovillain,
    #[serde(rename = "EXTENDED_V0952_POKEMON_SCOVILLAIN_NORMAL")]
    ExtendedV0952PokemonScovillainNormal,
    #[serde(rename = "EXTENDED_V0953_POKEMON_RELLOR")]
    ExtendedV0953PokemonRellor,
    #[serde(rename = "EXTENDED_V0953_POKEMON_RELLOR_NORMAL")]
    ExtendedV0953PokemonRellorNormal,
    #[serde(rename = "EXTENDED_V0954_POKEMON_RABSCA")]
    ExtendedV0954PokemonRabsca,
    #[serde(rename = "EXTENDED_V0954_POKEMON_RABSCA_NORMAL")]
    ExtendedV0954PokemonRabscaNormal,
    #[serde(rename = "EXTENDED_V0955_POKEMON_FLITTLE")]
    ExtendedV0955PokemonFlittle,
    #[serde(rename = "EXTENDED_V0955_POKEMON_FLITTLE_NORMAL")]
    ExtendedV0955PokemonFlittleNormal,
    #[serde(rename = "EXTENDED_V0956_POKEMON_ESPATHRA")]
    ExtendedV0956PokemonEspathra,
    #[serde(rename = "EXTENDED_V0956_POKEMON_ESPATHRA_NORMAL")]
    ExtendedV0956PokemonEspathraNormal,
    #[serde(rename = "EXTENDED_V0957_POKEMON_TINKATINK")]
    ExtendedV0957PokemonTinkatink,
    #[serde(rename = "EXTENDED_V0957_POKEMON_TINKATINK_NORMAL")]
    ExtendedV0957PokemonTinkatinkNormal,
    #[serde(rename = "EXTENDED_V0958_POKEMON_TINKATUFF")]
    ExtendedV0958PokemonTinkatuff,
    #[serde(rename = "EXTENDED_V0958_POKEMON_TINKATUFF_NORMAL")]
    ExtendedV0958PokemonTinkatuffNormal,
    #[serde(rename = "EXTENDED_V0959_POKEMON_TINKATON")]
    ExtendedV0959PokemonTinkaton,
    #[serde(rename = "EXTENDED_V0959_POKEMON_TINKATON_NORMAL")]
    ExtendedV0959PokemonTinkatonNormal,
    #[serde(rename = "EXTENDED_V0960_POKEMON_WIGLETT")]
    ExtendedV0960PokemonWiglett,
    #[serde(rename = "EXTENDED_V0960_POKEMON_WIGLETT_NORMAL")]
    ExtendedV0960PokemonWiglettNormal,
    #[serde(rename = "EXTENDED_V0961_POKEMON_WUGTRIO")]
    ExtendedV0961PokemonWugtrio,
    #[serde(rename = "EXTENDED_V0961_POKEMON_WUGTRIO_NORMAL")]
    ExtendedV0961PokemonWugtrioNormal,
    #[serde(rename = "EXTENDED_V0962_POKEMON_BOMBIRDIER")]
    ExtendedV0962PokemonBombirdier,
    #[serde(rename = "EXTENDED_V0962_POKEMON_BOMBIRDIER_NORMAL")]
    ExtendedV0962PokemonBombirdierNormal,
    #[serde(rename = "EXTENDED_V0963_POKEMON_FINIZEN")]
    ExtendedV0963PokemonFinizen,
    #[serde(rename = "EXTENDED_V0963_POKEMON_FINIZEN_NORMAL")]
    ExtendedV0963PokemonFinizenNormal,
    #[serde(rename = "EXTENDED_V0964_POKEMON_PALAFIN")]
    ExtendedV0964PokemonPalafin,
    #[serde(rename = "EXTENDED_V0964_POKEMON_PALAFIN_HERO")]
    ExtendedV0964PokemonPalafinHero,
    #[serde(rename = "EXTENDED_V0964_POKEMON_PALAFIN_ZERO")]
    ExtendedV0964PokemonPalafinZero,
    #[serde(rename = "EXTENDED_V0965_POKEMON_VAROOM")]
    ExtendedV0965PokemonVaroom,
    #[serde(rename = "EXTENDED_V0965_POKEMON_VAROOM_NORMAL")]
    ExtendedV0965PokemonVaroomNormal,
    #[serde(rename = "EXTENDED_V0966_POKEMON_REVAVROOM")]
    ExtendedV0966PokemonRevavroom,
    #[serde(rename = "EXTENDED_V0966_POKEMON_REVAVROOM_NORMAL")]
    ExtendedV0966PokemonRevavroomNormal,
    #[serde(rename = "EXTENDED_V0967_POKEMON_CYCLIZAR")]
    ExtendedV0967PokemonCyclizar,
    #[serde(rename = "EXTENDED_V0967_POKEMON_CYCLIZAR_NORMAL")]
    ExtendedV0967PokemonCyclizarNormal,
    #[serde(rename = "EXTENDED_V0968_POKEMON_ORTHWORM")]
    ExtendedV0968PokemonOrthworm,
    #[serde(rename = "EXTENDED_V0968_POKEMON_ORTHWORM_NORMAL")]
    ExtendedV0968PokemonOrthwormNormal,
    #[serde(rename = "EXTENDED_V0969_POKEMON_GLIMMET")]
    ExtendedV0969PokemonGlimmet,
    #[serde(rename = "EXTENDED_V0969_POKEMON_GLIMMET_NORMAL")]
    ExtendedV0969PokemonGlimmetNormal,
    #[serde(rename = "EXTENDED_V0970_POKEMON_GLIMMORA")]
    ExtendedV0970PokemonGlimmora,
    #[serde(rename = "EXTENDED_V0970_POKEMON_GLIMMORA_NORMAL")]
    ExtendedV0970PokemonGlimmoraNormal,
    #[serde(rename = "EXTENDED_V0971_POKEMON_GREAVARD")]
    ExtendedV0971PokemonGreavard,
    #[serde(rename = "EXTENDED_V0971_POKEMON_GREAVARD_NORMAL")]
    ExtendedV0971PokemonGreavardNormal,
    #[serde(rename = "EXTENDED_V0972_POKEMON_HOUNDSTONE")]
    ExtendedV0972PokemonHoundstone,
    #[serde(rename = "EXTENDED_V0972_POKEMON_HOUNDSTONE_NORMAL")]
    ExtendedV0972PokemonHoundstoneNormal,
    #[serde(rename = "EXTENDED_V0973_POKEMON_FLAMIGO")]
    ExtendedV0973PokemonFlamigo,
    #[serde(rename = "EXTENDED_V0973_POKEMON_FLAMIGO_NORMAL")]
    ExtendedV0973PokemonFlamigoNormal,
    #[serde(rename = "EXTENDED_V0974_POKEMON_CETODDLE")]
    ExtendedV0974PokemonCetoddle,
    #[serde(rename = "EXTENDED_V0974_POKEMON_CETODDLE_NORMAL")]
    ExtendedV0974PokemonCetoddleNormal,
    #[serde(rename = "EXTENDED_V0975_POKEMON_CETITAN")]
    ExtendedV0975PokemonCetitan,
    #[serde(rename = "EXTENDED_V0975_POKEMON_CETITAN_NORMAL")]
    ExtendedV0975PokemonCetitanNormal,
    #[serde(rename = "EXTENDED_V0976_POKEMON_VELUZA")]
    ExtendedV0976PokemonVeluza,
    #[serde(rename = "EXTENDED_V0976_POKEMON_VELUZA_NORMAL")]
    ExtendedV0976PokemonVeluzaNormal,
    #[serde(rename = "EXTENDED_V0977_POKEMON_DONDOZO")]
    ExtendedV0977PokemonDondozo,
    #[serde(rename = "EXTENDED_V0977_POKEMON_DONDOZO_NORMAL")]
    ExtendedV0977PokemonDondozoNormal,
    #[serde(rename = "EXTENDED_V0978_POKEMON_TATSUGIRI")]
    ExtendedV0978PokemonTatsugiri,
    #[serde(rename = "EXTENDED_V0978_POKEMON_TATSUGIRI_CURLY")]
    ExtendedV0978PokemonTatsugiriCurly,
    #[serde(rename = "EXTENDED_V0978_POKEMON_TATSUGIRI_DROOPY")]
    ExtendedV0978PokemonTatsugiriDroopy,
    #[serde(rename = "EXTENDED_V0978_POKEMON_TATSUGIRI_STRETCHY")]
    ExtendedV0978PokemonTatsugiriStretchy,
    #[serde(rename = "EXTENDED_V0979_POKEMON_ANNIHILAPE")]
    ExtendedV0979PokemonAnnihilape,
    #[serde(rename = "EXTENDED_V0979_POKEMON_ANNIHILAPE_NORMAL")]
    ExtendedV0979PokemonAnnihilapeNormal,
    #[serde(rename = "EXTENDED_V0980_POKEMON_CLODSIRE")]
    ExtendedV0980PokemonClodsire,
    #[serde(rename = "EXTENDED_V0980_POKEMON_CLODSIRE_NORMAL")]
    ExtendedV0980PokemonClodsireNormal,
    #[serde(rename = "EXTENDED_V0980_POKEMON_CLODSIRE_WINTER_2026_01")]
    ExtendedV0980PokemonClodsireWinter202601,
    #[serde(rename = "EXTENDED_V0981_POKEMON_FARIGIRAF")]
    ExtendedV0981PokemonFarigiraf,
    #[serde(rename = "EXTENDED_V0981_POKEMON_FARIGIRAF_NORMAL")]
    ExtendedV0981PokemonFarigirafNormal,
    #[serde(rename = "EXTENDED_V0982_POKEMON_DUDUNSPARCE")]
    ExtendedV0982PokemonDudunsparce,
    #[serde(rename = "EXTENDED_V0982_POKEMON_DUDUNSPARCE_THREE")]
    ExtendedV0982PokemonDudunsparceThree,
    #[serde(rename = "EXTENDED_V0982_POKEMON_DUDUNSPARCE_TWO")]
    ExtendedV0982PokemonDudunsparceTwo,
    #[serde(rename = "EXTENDED_V0983_POKEMON_KINGAMBIT")]
    ExtendedV0983PokemonKingambit,
    #[serde(rename = "EXTENDED_V0983_POKEMON_KINGAMBIT_NORMAL")]
    ExtendedV0983PokemonKingambitNormal,
    #[serde(rename = "EXTENDED_V0984_POKEMON_GREATTUSK")]
    ExtendedV0984PokemonGreattusk,
    #[serde(rename = "EXTENDED_V0984_POKEMON_GREATTUSK_NORMAL")]
    ExtendedV0984PokemonGreattuskNormal,
    #[serde(rename = "EXTENDED_V0985_POKEMON_SCREAMTAIL")]
    ExtendedV0985PokemonScreamtail,
    #[serde(rename = "EXTENDED_V0985_POKEMON_SCREAMTAIL_NORMAL")]
    ExtendedV0985PokemonScreamtailNormal,
    #[serde(rename = "EXTENDED_V0986_POKEMON_BRUTEBONNET")]
    ExtendedV0986PokemonBrutebonnet,
    #[serde(rename = "EXTENDED_V0986_POKEMON_BRUTEBONNET_NORMAL")]
    ExtendedV0986PokemonBrutebonnetNormal,
    #[serde(rename = "EXTENDED_V0987_POKEMON_FLUTTERMANE")]
    ExtendedV0987PokemonFluttermane,
    #[serde(rename = "EXTENDED_V0987_POKEMON_FLUTTERMANE_NORMAL")]
    ExtendedV0987PokemonFluttermaneNormal,
    #[serde(rename = "EXTENDED_V0988_POKEMON_SLITHERWING")]
    ExtendedV0988PokemonSlitherwing,
    #[serde(rename = "EXTENDED_V0988_POKEMON_SLITHERWING_NORMAL")]
    ExtendedV0988PokemonSlitherwingNormal,
    #[serde(rename = "EXTENDED_V0989_POKEMON_SANDYSHOCKS")]
    ExtendedV0989PokemonSandyshocks,
    #[serde(rename = "EXTENDED_V0989_POKEMON_SANDYSHOCKS_NORMAL")]
    ExtendedV0989PokemonSandyshocksNormal,
    #[serde(rename = "EXTENDED_V0990_POKEMON_IRONTREADS")]
    ExtendedV0990PokemonIrontreads,
    #[serde(rename = "EXTENDED_V0990_POKEMON_IRONTREADS_NORMAL")]
    ExtendedV0990PokemonIrontreadsNormal,
    #[serde(rename = "EXTENDED_V0991_POKEMON_IRONBUNDLE")]
    ExtendedV0991PokemonIronbundle,
    #[serde(rename = "EXTENDED_V0991_POKEMON_IRONBUNDLE_NORMAL")]
    ExtendedV0991PokemonIronbundleNormal,
    #[serde(rename = "EXTENDED_V0992_POKEMON_IRONHANDS")]
    ExtendedV0992PokemonIronhands,
    #[serde(rename = "EXTENDED_V0992_POKEMON_IRONHANDS_NORMAL")]
    ExtendedV0992PokemonIronhandsNormal,
    #[serde(rename = "EXTENDED_V0993_POKEMON_IRONJUGULIS")]
    ExtendedV0993PokemonIronjugulis,
    #[serde(rename = "EXTENDED_V0993_POKEMON_IRONJUGULIS_NORMAL")]
    ExtendedV0993PokemonIronjugulisNormal,
    #[serde(rename = "EXTENDED_V0994_POKEMON_IRONMOTH")]
    ExtendedV0994PokemonIronmoth,
    #[serde(rename = "EXTENDED_V0994_POKEMON_IRONMOTH_NORMAL")]
    ExtendedV0994PokemonIronmothNormal,
    #[serde(rename = "EXTENDED_V0995_POKEMON_IRONTHORNS")]
    ExtendedV0995PokemonIronthorns,
    #[serde(rename = "EXTENDED_V0995_POKEMON_IRONTHORNS_NORMAL")]
    ExtendedV0995PokemonIronthornsNormal,
    #[serde(rename = "EXTENDED_V0996_POKEMON_FRIGIBAX")]
    ExtendedV0996PokemonFrigibax,
    #[serde(rename = "EXTENDED_V0996_POKEMON_FRIGIBAX_NORMAL")]
    ExtendedV0996PokemonFrigibaxNormal,
    #[serde(rename = "EXTENDED_V0997_POKEMON_ARCTIBAX")]
    ExtendedV0997PokemonArctibax,
    #[serde(rename = "EXTENDED_V0997_POKEMON_ARCTIBAX_NORMAL")]
    ExtendedV0997PokemonArctibaxNormal,
    #[serde(rename = "EXTENDED_V0998_POKEMON_BAXCALIBUR")]
    ExtendedV0998PokemonBaxcalibur,
    #[serde(rename = "EXTENDED_V0998_POKEMON_BAXCALIBUR_NORMAL")]
    ExtendedV0998PokemonBaxcaliburNormal,
    #[serde(rename = "EXTENDED_V0999_POKEMON_GIMMIGHOUL")]
    ExtendedV0999PokemonGimmighoul,
    #[serde(rename = "EXTENDED_V999_POKEMON_GIMMIGHOUL")]
    ExtendedV999PokemonGimmighoul,
    #[serde(rename = "EXTENDED_V0999_POKEMON_GIMMIGHOUL_COIN_A1")]
    ExtendedV0999PokemonGimmighoulCoinA1,
    #[serde(rename = "EXTENDED_V0999_POKEMON_GIMMIGHOUL_COIN_A2_2026")]
    ExtendedV0999PokemonGimmighoulCoinA22026,
    #[serde(rename = "EXTENDED_V0999_POKEMON_GIMMIGHOUL_NORMAL")]
    ExtendedV0999PokemonGimmighoulNormal,
    #[serde(rename = "EXTENDED_V1000_POKEMON_GHOLDENGO")]
    ExtendedV1000PokemonGholdengo,
    #[serde(rename = "EXTENDED_V1000_POKEMON_GHOLDENGO_NORMAL")]
    ExtendedV1000PokemonGholdengoNormal,
    #[serde(rename = "EXTENDED_V1001_POKEMON_WOCHIEN")]
    ExtendedV1001PokemonWochien,
    #[serde(rename = "EXTENDED_V1001_POKEMON_WOCHIEN_NORMAL")]
    ExtendedV1001PokemonWochienNormal,
    #[serde(rename = "EXTENDED_V1002_POKEMON_CHIENPAO")]
    ExtendedV1002PokemonChienpao,
    #[serde(rename = "EXTENDED_V1002_POKEMON_CHIENPAO_NORMAL")]
    ExtendedV1002PokemonChienpaoNormal,
    #[serde(rename = "EXTENDED_V1003_POKEMON_TINGLU")]
    ExtendedV1003PokemonTinglu,
    #[serde(rename = "EXTENDED_V1003_POKEMON_TINGLU_NORMAL")]
    ExtendedV1003PokemonTingluNormal,
    #[serde(rename = "EXTENDED_V1004_POKEMON_CHIYU")]
    ExtendedV1004PokemonChiyu,
    #[serde(rename = "EXTENDED_V1004_POKEMON_CHIYU_NORMAL")]
    ExtendedV1004PokemonChiyuNormal,
    #[serde(rename = "EXTENDED_V1005_POKEMON_ROARINGMOON")]
    ExtendedV1005PokemonRoaringmoon,
    #[serde(rename = "EXTENDED_V1005_POKEMON_ROARINGMOON_NORMAL")]
    ExtendedV1005PokemonRoaringmoonNormal,
    #[serde(rename = "EXTENDED_V1006_POKEMON_IRONVALIANT")]
    ExtendedV1006PokemonIronvaliant,
    #[serde(rename = "EXTENDED_V1006_POKEMON_IRONVALIANT_NORMAL")]
    ExtendedV1006PokemonIronvaliantNormal,
    #[serde(rename = "EXTENDED_V1007_POKEMON_KORAIDON")]
    ExtendedV1007PokemonKoraidon,
    #[serde(rename = "EXTENDED_V1007_POKEMON_KORAIDON_APEX")]
    ExtendedV1007PokemonKoraidonApex,
    #[serde(rename = "EXTENDED_V1008_POKEMON_MIRAIDON")]
    ExtendedV1008PokemonMiraidon,
    #[serde(rename = "EXTENDED_V1008_POKEMON_MIRAIDON_ULTIMATE")]
    ExtendedV1008PokemonMiraidonUltimate,
    #[serde(rename = "EXTENDED_V1009_POKEMON_WALKINGWAKE")]
    ExtendedV1009PokemonWalkingwake,
    #[serde(rename = "EXTENDED_V1009_POKEMON_WALKINGWAKE_NORMAL")]
    ExtendedV1009PokemonWalkingwakeNormal,
    #[serde(rename = "EXTENDED_V1010_POKEMON_IRONLEAVES")]
    ExtendedV1010PokemonIronleaves,
    #[serde(rename = "EXTENDED_V1010_POKEMON_IRONLEAVES_NORMAL")]
    ExtendedV1010PokemonIronleavesNormal,
    #[serde(rename = "EXTENDED_V1011_POKEMON_DIPPLIN")]
    ExtendedV1011PokemonDipplin,
    #[serde(rename = "EXTENDED_V1011_POKEMON_DIPPLIN_NORMAL")]
    ExtendedV1011PokemonDipplinNormal,
    #[serde(rename = "EXTENDED_V1012_POKEMON_POLTCHAGEIST")]
    ExtendedV1012PokemonPoltchageist,
    #[serde(rename = "EXTENDED_V1012_POKEMON_POLTCHAGEIST_ARTISAN")]
    ExtendedV1012PokemonPoltchageistArtisan,
    #[serde(rename = "EXTENDED_V1012_POKEMON_POLTCHAGEIST_COUNTERFEIT")]
    ExtendedV1012PokemonPoltchageistCounterfeit,
    #[serde(rename = "EXTENDED_V1013_POKEMON_SINISTCHA")]
    ExtendedV1013PokemonSinistcha,
    #[serde(rename = "EXTENDED_V1013_POKEMON_SINISTCHA_MASTERPIECE")]
    ExtendedV1013PokemonSinistchaMasterpiece,
    #[serde(rename = "EXTENDED_V1013_POKEMON_SINISTCHA_UNREMARKABLE")]
    ExtendedV1013PokemonSinistchaUnremarkable,
    #[serde(rename = "EXTENDED_V1014_POKEMON_OKIDOGI")]
    ExtendedV1014PokemonOkidogi,
    #[serde(rename = "EXTENDED_V1014_POKEMON_OKIDOGI_NORMAL")]
    ExtendedV1014PokemonOkidogiNormal,
    #[serde(rename = "EXTENDED_V1015_POKEMON_MUNKIDORI")]
    ExtendedV1015PokemonMunkidori,
    #[serde(rename = "EXTENDED_V1015_POKEMON_MUNKIDORI_NORMAL")]
    ExtendedV1015PokemonMunkidoriNormal,
    #[serde(rename = "EXTENDED_V1016_POKEMON_FEZANDIPITI")]
    ExtendedV1016PokemonFezandipiti,
    #[serde(rename = "EXTENDED_V1016_POKEMON_FEZANDIPITI_NORMAL")]
    ExtendedV1016PokemonFezandipitiNormal,
    #[serde(rename = "EXTENDED_V1017_POKEMON_OGERPON")]
    ExtendedV1017PokemonOgerpon,
    #[serde(rename = "EXTENDED_V1018_POKEMON_ARCHALUDON")]
    ExtendedV1018PokemonArchaludon,
    #[serde(rename = "EXTENDED_V1018_POKEMON_ARCHALUDON_NORMAL")]
    ExtendedV1018PokemonArchaludonNormal,
    #[serde(rename = "EXTENDED_V1019_POKEMON_HYDRAPPLE")]
    ExtendedV1019PokemonHydrapple,
    #[serde(rename = "EXTENDED_V1019_POKEMON_HYDRAPPLE_NORMAL")]
    ExtendedV1019PokemonHydrappleNormal,
    #[serde(rename = "EXTENDED_V1020_POKEMON_GOUGINGFIRE")]
    ExtendedV1020PokemonGougingfire,
    #[serde(rename = "EXTENDED_V1020_POKEMON_GOUGINGFIRE_NORMAL")]
    ExtendedV1020PokemonGougingfireNormal,
    #[serde(rename = "EXTENDED_V1021_POKEMON_RAGINGBOLT")]
    ExtendedV1021PokemonRagingbolt,
    #[serde(rename = "EXTENDED_V1021_POKEMON_RAGINGBOLT_NORMAL")]
    ExtendedV1021PokemonRagingboltNormal,
    #[serde(rename = "EXTENDED_V1022_POKEMON_IRONBOULDER")]
    ExtendedV1022PokemonIronboulder,
    #[serde(rename = "EXTENDED_V1022_POKEMON_IRONBOULDER_NORMAL")]
    ExtendedV1022PokemonIronboulderNormal,
    #[serde(rename = "EXTENDED_V1023_POKEMON_IRONCROWN")]
    ExtendedV1023PokemonIroncrown,
    #[serde(rename = "EXTENDED_V1023_POKEMON_IRONCROWN_NORMAL")]
    ExtendedV1023PokemonIroncrownNormal,
    #[serde(rename = "EXTENDED_V1024_POKEMON_TERAPAGOS")]
    ExtendedV1024PokemonTerapagos,
    #[serde(rename = "EXTENDED_V1024_POKEMON_TERAPAGOS_NORMAL")]
    ExtendedV1024PokemonTerapagosNormal,
    #[serde(rename = "EXTENDED_V1025_POKEMON_PECHARUNT")]
    ExtendedV1025PokemonPecharunt,
    #[serde(rename = "EXTENDED_V1025_POKEMON_PECHARUNT_NORMAL")]
    ExtendedV1025PokemonPecharuntNormal,
}
