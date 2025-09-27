import { useSolana } from '@/components/solana/use-solana'
import { WalletDropdown } from '@/components/wallet-dropdown'
import { AppHero } from '@/components/app-hero'
import { AppVotareUiProgramExplorerLink } from './ui/app-votare-ui-program-explorer-link'
import { AppVotareUiCreate } from './ui/app-votare-ui-create'
import { AppVotareUiProgram } from '@/features/app-votare/ui/app-votare-ui-program'

export default function AppVotareFeature() {
  const { account } = useSolana()

  if (!account) {
    return (
      <div className="max-w-4xl mx-auto">
        <div className="hero py-[64px]">
          <div className="hero-content text-center">
            <WalletDropdown />
          </div>
        </div>
      </div>
    )
  }

  return (
    <div>
      <AppHero title="AppVotare" subtitle={'Run the program by clicking the "Run program" button.'}>
        <p className="mb-6">
          <AppVotareUiProgramExplorerLink />
        </p>
        <AppVotareUiCreate account={account} />
      </AppHero>
      <AppVotareUiProgram />
    </div>
  )
}
