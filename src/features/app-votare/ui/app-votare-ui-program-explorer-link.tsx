import { APP_VOTARE_PROGRAM_ADDRESS } from '@project/anchor'
import { AppExplorerLink } from '@/components/app-explorer-link'
import { ellipsify } from '@wallet-ui/react'

export function AppVotareUiProgramExplorerLink() {
  return <AppExplorerLink address={APP_VOTARE_PROGRAM_ADDRESS} label={ellipsify(APP_VOTARE_PROGRAM_ADDRESS)} />
}
